//! Sales commission (spec 5.8): targets per agent per period, a suggested commission on net
//! collected revenue, and a final amount management approves.

use laravel::db;
use laravel::model::{create, update};
use laravel::time::civil::Date;
use laravel::validation::invalid;

use super::approvals::{self, COMMISSION, Submission};
use super::collections;
use super::ledger::{self, Account, COMMISSION_EXPENSE, COMMISSION_PAYABLE, Journal};
use super::share;
use crate::audit::{self, Entry};
use crate::models::Basis;
use crate::models::academy::{CommissionPayout, SalesAgent, SalesTarget};
use crate::models::{ApprovalStatus, Location, TransactionType, User};

/// Works out the commission for a target's period and sends it for approval. Below target the
/// base rate applies to everything collected; at or above it, the bonus rate does (an assumed
/// scheme until the real one is confirmed). Refunds settled in the period come off what was
/// collected, which is how a refund is recovered from the agent's next payout.
pub async fn calculate(user: &User, target: SalesTarget) -> laravel::Result<CommissionPayout> {
    if let Some(existing) = CommissionPayout::first_where(CommissionPayout::sales_target_id.eq(target.id)).await? {
        if existing.approval_status != ApprovalStatus::Rejected {
            invalid!(sales_target_id => "Commission for this target is already worked out.");
        }

        existing.delete().await?;
    }

    let agent = SalesAgent::find_or_fail(target.sales_agent_id).await?;
    let collections = collections::for_agent(agent.id, target.starts_on, target.ends_on).await?;
    let net = collections.net_cents();
    let achievement_bps = share(net.max(0), 10_000, target.target_cents.max(1)).min(i64::from(i32::MAX)) as i32;
    let rate = if achievement_bps >= 10_000 {
        target.bonus_rate_bps
    } else {
        target.base_rate_bps
    };
    let suggested = share(net, i64::from(rate), 10_000).max(0);
    let unit = super::unit().await?;

    let payout = db::transaction(async |_| {
        let mut payout = create!(CommissionPayout {
            sales_target_id: target.id,
            collected_cents: collections.collected_cents,
            refunds_cents: collections.refunded_cents,
            achievement_bps,
            suggested_cents: suggested,
        })
        .await?;

        let request = approvals::submit(
            user,
            Submission {
                transaction_type: TransactionType::Commission,
                subject_type: COMMISSION,
                subject_id: payout.id,
                amount_cents: suggested,
                summary: format!(
                    "Commission for {}, {} to {}: suggested {}",
                    agent.name,
                    target.starts_on,
                    target.ends_on,
                    super::lkr(suggested)
                ),
                payload: serde_json::to_value(&payout)?,
            },
        )
        .await?;

        update!(payout {
            approval_request_id: request.id
        })
        .await?;

        audit::record(
            Some(user),
            Entry::new("academy.commission.calculated", "academy_commission_payout", payout.id)
                .unit(unit.id)
                .after(&payout),
        )
        .await?;

        Ok(payout)
    })
    .await?;

    CommissionPayout::find_or_fail(payout.id).await
}

/// Signs off the commission's current approval level, optionally setting a final amount that
/// differs from the suggestion.
pub async fn sign_off(
    approver: &User,
    mut payout: CommissionPayout,
    approved_cents: Option<i64>,
    note: Option<String>,
) -> laravel::Result<CommissionPayout> {
    let Some(request_id) = payout.approval_request_id else {
        invalid!(payout => "This commission isn't waiting for approval.");
    };

    if approved_cents.is_some_and(|cents| cents < 0) {
        invalid!(approved_cents => "The commission can't be negative.");
    }

    db::transaction(async |_| {
        if approved_cents.is_some() || note.is_some() {
            update!(payout {
                approved_cents: approved_cents.or(payout.approved_cents),
                approval_note: note.clone().or(payout.approval_note.clone()),
            })
            .await?;
        }

        crate::approvals::approve(approver, request_id).await
    })
    .await?;

    CommissionPayout::find_or_fail(payout.id).await
}

/// Books an approved commission at the amount management set, or the suggestion if they didn't.
pub async fn approve(payout_id: u64) -> laravel::Result<()> {
    let mut payout = CommissionPayout::find_or_fail(payout_id).await?;

    if payout.approval_status == ApprovalStatus::Approved {
        return Ok(());
    }

    let target = SalesTarget::find_or_fail(payout.sales_target_id).await?;
    let amount = payout.approved_cents.unwrap_or(payout.suggested_cents);

    ledger::post(
        Journal::new(
            Basis::Accrual,
            "academy_commission",
            payout.id,
            target.ends_on,
            location().await?,
            format!("Sales commission {} to {}", target.starts_on, target.ends_on),
        )
        .debit(COMMISSION_EXPENSE, amount)
        .credit(COMMISSION_PAYABLE, amount),
    )
    .await?;

    update!(payout {
        approval_status: ApprovalStatus::Approved,
        approved_cents: amount,
    })
    .await?;

    Ok(())
}

pub async fn pay(
    user: &User,
    mut payout: CommissionPayout,
    bank_account_id: u64,
    paid_on: Date,
) -> laravel::Result<CommissionPayout> {
    if payout.approval_status != ApprovalStatus::Approved || payout.paid_on.is_some() {
        invalid!(payout => "Only an approved, unpaid commission can be paid.");
    }

    let amount = payout.approved_cents.unwrap_or(payout.suggested_cents);
    let location_id = location().await?;
    let unit = super::unit().await?;
    let memo = format!("Sales commission {} paid", payout.id);

    db::transaction(async |_| {
        let before = payout.clone();

        ledger::post(
            Journal::new(
                Basis::Accrual,
                "academy_commission_payment",
                payout.id,
                paid_on,
                location_id,
                &memo,
            )
            .debit(COMMISSION_PAYABLE, amount)
            .credit(Account::Bank(bank_account_id), amount),
        )
        .await?;

        ledger::post(
            Journal::new(
                Basis::Cash,
                "academy_commission_payment",
                payout.id,
                paid_on,
                location_id,
                &memo,
            )
            .debit(COMMISSION_EXPENSE, amount)
            .credit(Account::Bank(bank_account_id), amount),
        )
        .await?;

        update!(payout {
            paid_on,
            paid_from_bank_account_id: bank_account_id
        })
        .await?;

        audit::record(
            Some(user),
            Entry::new("academy.commission.paid", "academy_commission_payout", payout.id)
                .unit(unit.id)
                .before(&before)
                .after(&payout),
        )
        .await?;

        Ok(payout)
    })
    .await
}

pub struct NewTarget {
    pub sales_agent_id: u64,
    pub starts_on: Date,
    pub ends_on: Date,
    pub target_cents: i64,
    pub base_rate_bps: i32,
    pub bonus_rate_bps: i32,
}

pub async fn set_target(user: &User, new: NewTarget) -> laravel::Result<SalesTarget> {
    if new.ends_on < new.starts_on {
        invalid!(ends_on => "The period must end after it starts.");
    }

    let unit = super::unit().await?;

    db::transaction(async |_| {
        let target = create!(SalesTarget {
            sales_agent_id: new.sales_agent_id,
            starts_on: new.starts_on,
            ends_on: new.ends_on,
            target_cents: new.target_cents,
            base_rate_bps: new.base_rate_bps,
            bonus_rate_bps: new.bonus_rate_bps,
            set_by: user.id,
        })
        .await?;

        audit::record(
            Some(user),
            Entry::new("academy.sales_target.set", "academy_sales_target", target.id)
                .unit(unit.id)
                .after(&target),
        )
        .await?;

        Ok(target)
    })
    .await
}

/// Commission isn't tied to one batch, so it's booked at the Academy's first location.
async fn location() -> laravel::Result<u64> {
    let unit = super::unit().await?;

    Ok(Location::query()
        .filter(Location::business_unit_id.eq(unit.id))
        .order_by(Location::id.asc())
        .first_or_fail()
        .await?
        .id)
}
