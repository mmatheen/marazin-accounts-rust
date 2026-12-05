use laravel::db;
use laravel::model::{create, update};
use laravel::time::civil::Date;
use laravel::validation::invalid;

use super::approvals::{self, DISCOUNT, Submission};
use super::enrolments::Billing;
use super::ledger::{self, DEFERRED_REVENUE, Journal, RECEIVABLES};
use crate::audit::{self, Entry};
use crate::models::Basis;
use crate::models::academy::{Discount, DiscountKind, Installment, InstallmentStatus, Payment};
use crate::models::{ApprovalStatus, TransactionType, User};

pub struct NewDiscount {
    pub enrolment_id: u64,
    pub kind: DiscountKind,
    pub description: String,
    pub amount_cents: i64,
}

/// Requests a discount on what a student still owes. Every discount carries a type and a written
/// description; the approval rules decide whether it needs sign-off (spec 5.4).
pub async fn request(user: &User, new: NewDiscount) -> laravel::Result<Discount> {
    if new.description.trim().is_empty() {
        invalid!(description => "Describe why the discount is given.");
    }

    let billing = Billing::load(new.enrolment_id).await?;
    let available = discountable_cents(&billing).await?;

    if new.amount_cents <= 0 || new.amount_cents > available {
        invalid!(amount_cents => format!("The discount must be between LKR 0.01 and {}.", super::lkr(available)));
    }

    let unit = super::unit().await?;

    let discount = db::transaction(async |_| {
        let mut discount = create!(Discount {
            enrolment_id: billing.enrolment.id,
            kind: new.kind,
            description: new.description.trim(),
            amount_cents: new.amount_cents,
            requested_by: user.id,
        })
        .await?;

        let request = approvals::submit(
            user,
            Submission {
                transaction_type: TransactionType::Discount,
                subject_type: DISCOUNT,
                subject_id: discount.id,
                amount_cents: discount.amount_cents,
                summary: format!(
                    "{} discount of {} on {}",
                    serde_json::to_value(discount.kind)?.as_str().unwrap_or_default(),
                    super::lkr(discount.amount_cents),
                    billing.invoice.number
                ),
                payload: serde_json::to_value(&discount)?,
            },
        )
        .await?;

        update!(discount {
            approval_request_id: request.id
        })
        .await?;

        audit::record(
            Some(user),
            Entry::new("academy.discount.requested", "academy_discount", discount.id)
                .unit(unit.id)
                .after(&discount),
        )
        .await?;

        Ok(discount)
    })
    .await?;

    Discount::find_or_fail(discount.id).await
}

/// Takes an approved discount off the last instalments first. Where an instalment is already on
/// the books, the receivable and deferred revenue come down with it.
pub async fn apply(discount_id: u64) -> laravel::Result<()> {
    let mut discount = Discount::find_or_fail(discount_id).await?;

    if discount.applied_at.is_some() {
        return Ok(());
    }

    let mut billing = Billing::load(discount.enrolment_id).await?;
    let mut remaining = discount.amount_cents;
    let mut booked = 0;

    for mut installment in billing.open_installments().await?.into_iter().rev() {
        if remaining == 0 {
            break;
        }

        let cut = remaining.min(revenue_still_open(&installment));

        if cut <= 0 {
            continue;
        }

        let amount = installment.amount_cents - cut;
        let status = if amount == installment.paid_cents {
            InstallmentStatus::Paid
        } else {
            installment.status
        };

        if installment.is_posted() {
            booked += cut;
        }

        update!(installment {
            amount_cents: amount,
            status
        })
        .await?;

        remaining -= cut;
    }

    if remaining > 0 {
        invalid!(amount_cents => "The balance changed since the discount was requested; request it again.");
    }

    let today: Date = laravel::time::today();

    ledger::post(
        Journal::for_batch(
            Basis::Accrual,
            "academy_discount",
            discount.id,
            today,
            &billing.batch,
            format!("Discount on {}: {}", billing.invoice.number, discount.description),
        )
        .debit(DEFERRED_REVENUE, booked)
        .credit(RECEIVABLES, booked),
    )
    .await?;

    let invoice = &mut billing.invoice;

    update!(invoice {
        discount_cents: invoice.discount_cents + discount.amount_cents,
        revenue_cents: invoice.revenue_cents - discount.amount_cents,
        revenue_billed_cents: invoice.revenue_billed_cents - booked,
    })
    .await?;

    update!(discount {
        approval_status: ApprovalStatus::Approved,
        applied_at: laravel::now(),
    })
    .await?;

    Ok(())
}

/// How much a discount may still take: what's owed, less fees held for the awarding body, less
/// discounts already waiting for approval.
pub async fn discountable_cents(billing: &Billing) -> laravel::Result<i64> {
    let open: i64 = billing
        .installments()
        .await?
        .iter()
        .filter(|installment| {
            matches!(
                installment.status,
                InstallmentStatus::Scheduled | InstallmentStatus::Due
            )
        })
        .map(Installment::open_cents)
        .sum();

    let pass_through_paid: i64 = Payment::query()
        .filter(Payment::enrolment_id.eq(billing.enrolment.id))
        .sum(Payment::pass_through_cents)
        .await?
        .unwrap_or(0);

    let pending: i64 = Discount::query()
        .filter(Discount::enrolment_id.eq(billing.enrolment.id))
        .filter(Discount::approval_status.eq(ApprovalStatus::Pending))
        .sum(Discount::amount_cents)
        .await?
        .unwrap_or(0);

    Ok((open - (billing.invoice.pass_through_cents - pass_through_paid) - pending).max(0))
}

fn revenue_still_open(installment: &Installment) -> i64 {
    let pass_through_unpaid = (installment.pass_through_cents - installment.paid_cents).max(0);

    installment.open_cents() - pass_through_unpaid
}
