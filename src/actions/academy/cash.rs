//! Onsite cash, from the front desk to the bank (spec 5.3): the admin records receipts, hands
//! the cash to accounts with a denomination count, accounts acknowledges it, then deposits it.

use std::collections::BTreeMap;

use laravel::db::{self, Json};
use laravel::model::{create, update};
use laravel::time::civil::Date;
use laravel::validation::invalid;

use super::ledger::{self, Account, CASH_ON_HAND, Journal};
use crate::audit::{self, Entry};
use crate::models::Basis;
use crate::models::User;
use crate::models::academy::{Batch, CashHandover, CustodyStatus, Enrolment, Payment, PaymentMethod};

pub struct NewHandover {
    pub payment_ids: Vec<u64>,
    pub received_by: u64,
    pub denominations: BTreeMap<String, i64>,
}

pub async fn hand_over(user: &User, new: NewHandover) -> laravel::Result<CashHandover> {
    let payments = Payment::find_many(new.payment_ids.clone()).await?;

    let all_with_admin = payments.len() == new.payment_ids.len()
        && payments.iter().all(|payment| {
            payment.method == PaymentMethod::Cash && payment.custody_status == Some(CustodyStatus::WithAdmin)
        });

    if new.payment_ids.is_empty() || !all_with_admin {
        invalid!(payment_ids => "Choose cash receipts that haven't been handed over yet.");
    }

    let amount: i64 = payments.iter().map(|payment| payment.amount_cents).sum();
    let Some(counted) = denomination_total(&new.denominations) else {
        invalid!(denominations => "Each denomination must be a note or coin value with a count.");
    };

    if counted != amount {
        invalid!(denominations => format!(
            "The count comes to {} but the receipts total {}.",
            super::lkr(counted),
            super::lkr(amount)
        ));
    }

    let unit = super::unit().await?;

    db::transaction(async |_| {
        let handover = create!(CashHandover {
            handed_over_by: user.id,
            received_by: new.received_by,
            amount_cents: amount,
            denominations: Json(new.denominations.clone()),
        })
        .await?;

        update!(Payment::query().filter(Payment::id.is_in(new.payment_ids.clone())) {
            custody_status: CustodyStatus::HandedOver,
            cash_handover_id: handover.id,
        })
        .await?;

        audit::record(
            Some(user),
            Entry::new("academy.cash.handed_over", "academy_cash_handover", handover.id)
                .unit(unit.id)
                .after(&handover),
        )
        .await?;

        Ok(handover)
    })
    .await
}

/// Accounts confirms it received the cash. Only the person it was handed to can.
pub async fn acknowledge(user: &User, mut handover: CashHandover) -> laravel::Result<CashHandover> {
    laravel::abort_unless(handover.received_by == user.id, 403)?;

    if handover.acknowledged_at.is_none() {
        update!(handover {
            acknowledged_at: laravel::now()
        })
        .await?;
    }

    Ok(handover)
}

pub struct Deposit {
    pub bank_account_id: u64,
    pub deposited_on: Date,
    pub reference: Option<String>,
}

pub async fn deposit(user: &User, mut handover: CashHandover, deposit: Deposit) -> laravel::Result<CashHandover> {
    if handover.acknowledged_at.is_none() {
        invalid!(handover => "Accounts must acknowledge the cash before it's deposited.");
    }

    if handover.deposited_on.is_some() {
        invalid!(handover => "This cash is already deposited.");
    }

    let payments = Payment::query()
        .filter(Payment::cash_handover_id.eq(handover.id))
        .get()
        .await?;
    let first = payments.first().ok_or_else(|| laravel::abort(409))?;
    let enrolment = Enrolment::find_or_fail(first.enrolment_id).await?;
    let batch = Batch::find_or_fail(enrolment.batch_id).await?;
    let unit = super::unit().await?;

    db::transaction(async |_| {
        let before = handover.clone();

        ledger::post(
            Journal::new(
                Basis::Both,
                "academy_cash_deposit",
                handover.id,
                deposit.deposited_on,
                batch.location_id,
                format!("Cash handover {} deposited", handover.id),
            )
            .debit(Account::Bank(deposit.bank_account_id), handover.amount_cents)
            .credit(CASH_ON_HAND, handover.amount_cents),
        )
        .await?;

        update!(handover {
            bank_account_id: deposit.bank_account_id,
            deposited_on: deposit.deposited_on,
            deposit_reference: deposit.reference.clone(),
        })
        .await?;

        update!(Payment::query().filter(Payment::cash_handover_id.eq(handover.id)) {
            custody_status: CustodyStatus::Deposited,
        })
        .await?;

        audit::record(
            Some(user),
            Entry::new("academy.cash.deposited", "academy_cash_handover", handover.id)
                .unit(unit.id)
                .before(&before)
                .after(&handover),
        )
        .await?;

        Ok(handover)
    })
    .await
}

/// Totals a count like `{"5000": 3, "100": 4}` in cents, or `None` if a value or count is invalid.
fn denomination_total(denominations: &BTreeMap<String, i64>) -> Option<i64> {
    denominations.iter().try_fold(0_i64, |total, (value, count)| {
        let rupees: i64 = value.parse().ok().filter(|rupees| *rupees > 0)?;

        (*count >= 0).then(|| total + rupees * 100 * count)
    })
}
