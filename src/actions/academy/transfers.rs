use laravel::db;
use laravel::model::{create, update};
use laravel::time::civil::Date;
use laravel::validation::invalid;

use super::discounts::{self, NewDiscount};
use super::enrolments::{self, Billing, NewEnrolment};
use super::ledger::{self, DEFERRED_REVENUE, Journal, PASS_THROUGH, RECEIVABLES, STUDENT_CREDIT};
use super::payments::{self, NewPayment};
use super::refunds;
use crate::audit::{self, Entry};
use crate::models::Basis;
use crate::models::academy::{
    Batch, DiscountKind, Enrolment, EnrolmentStatus, InstallmentStatus, Payment, PaymentMethod, PlanStep, Refund,
    RefundBearer, RefundSettlement, Student, StudentCredit,
};
use crate::models::{ApprovalStatus, User};

pub struct Transfer {
    pub batch_id: u64,
    pub enrolled_on: Date,
    pub plan: Option<Vec<PlanStep>>,
    pub deduction_cents: i64,
    pub discount_cents: i64,
    pub discount_description: Option<String>,
}

/// Moves a student to another batch (spec 5.5): the old enrolment is closed as transferred,
/// everything they paid moves across as credit (less any deduction), a new enrolment is billed in the
/// new batch, and the credit settles it. Mentor and commission figures follow automatically
/// because both are worked out from each batch's net collections.
pub async fn transfer(user: &User, old: Enrolment, transfer: Transfer) -> laravel::Result<Billing> {
    if !old.is_active() {
        invalid!(enrolment => "Only an active enrolment can be transferred.");
    }

    if old.batch_id == transfer.batch_id {
        invalid!(batch_id => "Choose a different batch.");
    }

    let new_batch = Batch::find_or_fail(transfer.batch_id).await?;
    let paid = refunds::refundable_cents(old.id).await?;

    if transfer.deduction_cents < 0 || transfer.deduction_cents > paid {
        invalid!(deduction_cents => format!("The deduction can't be more than the {} paid.", super::lkr(paid)));
    }

    let discount_description = transfer.discount_description.clone().unwrap_or_default();

    if transfer.discount_cents > 0 && discount_description.trim().is_empty() {
        invalid!(discount_description => "Describe why the discount is given.");
    }

    let unit = super::unit().await?;

    // Boxed: the whole transfer nests enrol, settle, record and request in one future, which is
    // big enough to overflow a 2 MB worker stack in debug builds.
    let billing = Box::pin(db::transaction(async |_| {
        let old_billing = Billing::load(old.id).await?;
        close_old_enrolment(&old_billing, &new_batch, transfer.enrolled_on).await?;

        if paid > 0 {
            let refund = create!(Refund {
                enrolment_id: old.id,
                amount_cents: paid,
                admin_deduction_cents: transfer.deduction_cents,
                settlement: RefundSettlement::StudentCredit,
                reason: format!("Transferred to batch {}", new_batch.code),
                approval_status: ApprovalStatus::Approved,
                requested_by: user.id,
                borne_by: RefundBearer::Company,
            })
            .await?;

            Box::pin(refunds::settle(refund.id)).await?;
        }

        move_pass_through_to_credit(&old_billing, transfer.enrolled_on).await?;

        let billing = Box::pin(enrolments::enrol(
            user,
            NewEnrolment {
                student_id: old.student_id,
                batch_id: new_batch.id,
                sales_agent_id: old.sales_agent_id,
                enrolled_on: transfer.enrolled_on,
                plan: transfer.plan.clone(),
                transferred_from_id: Some(old.id),
            },
        ))
        .await?;

        let student = Student::find_or_fail(old.student_id).await?;
        let credit = student
            .credit_balance()
            .await?
            .min(payments::balance_cents(&billing).await?);

        if credit > 0 {
            Box::pin(payments::record(
                Some(user),
                NewPayment {
                    enrolment_id: billing.enrolment.id,
                    received_on: transfer.enrolled_on,
                    amount_cents: credit,
                    method: PaymentMethod::StudentCredit,
                    reference: Some(format!("Transfer from {}", old_billing.invoice.number)),
                    bank_account_id: None,
                    payhere_payment_id: None,
                },
            ))
            .await?;
        }

        if transfer.discount_cents > 0 {
            Box::pin(discounts::request(
                user,
                NewDiscount {
                    enrolment_id: billing.enrolment.id,
                    kind: DiscountKind::BatchTransfer,
                    description: discount_description.clone(),
                    amount_cents: transfer.discount_cents,
                },
            ))
            .await?;
        }

        audit::record(
            Some(user),
            Entry::new("academy.enrolment.transferred", "academy_enrolment", old.id)
                .unit(unit.id)
                .before(&old)
                .after(&billing.enrolment),
        )
        .await?;

        Ok(billing)
    }))
    .await?;

    Billing::load(billing.enrolment.id).await
}

/// Awarding-body fees already paid move across with the rest of the money; the new invoice
/// charges them again, so the liability ends up the same.
async fn move_pass_through_to_credit(billing: &Billing, on: Date) -> laravel::Result<()> {
    let paid: i64 = Payment::query()
        .filter(Payment::enrolment_id.eq(billing.enrolment.id))
        .sum(Payment::pass_through_cents)
        .await?
        .unwrap_or(0);

    if paid == 0 {
        return Ok(());
    }

    ledger::post(
        Journal::for_batch(
            Basis::Both,
            "academy_transfer_pass_through",
            billing.enrolment.id,
            on,
            &billing.batch,
            format!(
                "Awarding-body fees on {} moved to student credit",
                billing.invoice.number
            ),
        )
        .debit(PASS_THROUGH, paid)
        .credit(STUDENT_CREDIT, paid),
    )
    .await?;

    create!(StudentCredit {
        student_id: billing.enrolment.student_id,
        amount_cents: paid,
        source_type: "academy_transfer",
        source_id: billing.enrolment.id,
        memo: format!("Awarding-body fees paid on {}", billing.invoice.number),
    })
    .await?;

    Ok(())
}

/// Cancels what's left of the old invoice: instalments still to come are dropped, and any already
/// on the books but unpaid come back off receivables.
async fn close_old_enrolment(billing: &Billing, new_batch: &Batch, on: Date) -> laravel::Result<()> {
    let mut invoice = billing.invoice.clone();

    for mut installment in billing.open_installments().await? {
        if installment.is_posted() && installment.open_cents() > 0 {
            let pass_through_unpaid = (installment.pass_through_cents - installment.paid_cents).max(0);
            let revenue = installment.open_cents() - pass_through_unpaid;

            ledger::post(
                Journal::for_batch(
                    Basis::Accrual,
                    "academy_transfer_reversal",
                    installment.id,
                    on,
                    &billing.batch,
                    format!(
                        "{} instalment {} cancelled on transfer",
                        invoice.number, installment.sequence
                    ),
                )
                .debit(DEFERRED_REVENUE, revenue)
                .debit(PASS_THROUGH, pass_through_unpaid)
                .credit(RECEIVABLES, installment.open_cents()),
            )
            .await?;

            update!(invoice {
                revenue_billed_cents: invoice.revenue_billed_cents - revenue,
                pass_through_billed_cents: invoice.pass_through_billed_cents - pass_through_unpaid,
            })
            .await?;
        }

        update!(installment {
            status: InstallmentStatus::Uncollectable
        })
        .await?;
    }

    let mut enrolment = billing.enrolment.clone();

    update!(enrolment {
        status: EnrolmentStatus::Transferred,
        dropped_on: on,
        drop_reason: format!("Transferred to batch {}", new_batch.code),
    })
    .await?;

    Ok(())
}
