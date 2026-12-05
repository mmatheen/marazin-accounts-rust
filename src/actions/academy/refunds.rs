use laravel::db;
use laravel::model::{create, update};
use laravel::time::civil::Date;
use laravel::validation::invalid;

use super::approvals::{self, REFUND, Submission};
use super::enrolments::Billing;
use super::ledger::{
    self, Account, CASH_ON_HAND, COURSE_REVENUE, DEFERRED_REVENUE, Journal, REFUNDS_PAYABLE, STUDENT_CREDIT,
};
use super::numbering::{self, CREDIT_NOTE};
use crate::audit::{self, Entry};
use crate::models::Basis;
use crate::models::academy::{MentorAssignment, Payment, Refund, RefundBearer, RefundSettlement, StudentCredit};
use crate::models::{ApprovalStatus, TransactionType, User};

pub struct NewRefund {
    pub enrolment_id: u64,
    pub amount_cents: i64,
    pub admin_deduction_cents: i64,
    pub settlement: RefundSettlement,
    pub reason: String,
}

/// Requests a full or partial refund, paid out or kept as student credit, and sends it for
/// approval (spec 5.6). Nothing posts until the final level signs off.
pub async fn request(user: &User, new: NewRefund) -> laravel::Result<Refund> {
    if new.reason.trim().is_empty() {
        invalid!(reason => "Give a reason for the refund.");
    }

    let billing = Billing::load(new.enrolment_id).await?;
    let refundable = refundable_cents(billing.enrolment.id).await?;

    if new.amount_cents <= 0 || new.amount_cents > refundable {
        invalid!(amount_cents => format!("The refund must be between LKR 0.01 and {}.", super::lkr(refundable)));
    }

    if new.admin_deduction_cents < 0 || new.admin_deduction_cents > new.amount_cents {
        invalid!(admin_deduction_cents => "The admin deduction can't be more than the refund.");
    }

    let unit = super::unit().await?;

    let refund = db::transaction(async |_| {
        let mut refund = create!(Refund {
            enrolment_id: billing.enrolment.id,
            amount_cents: new.amount_cents,
            admin_deduction_cents: new.admin_deduction_cents,
            settlement: new.settlement,
            reason: new.reason.trim(),
            requested_by: user.id,
        })
        .await?;

        let request = approvals::submit(
            user,
            Submission {
                transaction_type: TransactionType::Refund,
                subject_type: REFUND,
                subject_id: refund.id,
                amount_cents: refund.amount_cents,
                summary: format!(
                    "Refund of {} on {}",
                    super::lkr(refund.amount_cents),
                    billing.invoice.number
                ),
                payload: serde_json::to_value(&refund)?,
            },
        )
        .await?;

        update!(refund {
            approval_request_id: request.id
        })
        .await?;

        audit::record(
            Some(user),
            Entry::new("academy.refund.requested", "academy_refund", refund.id)
                .unit(unit.id)
                .after(&refund),
        )
        .await?;

        Ok(refund)
    })
    .await?;

    Refund::find_or_fail(refund.id).await
}

/// Signs off the refund's current approval level. Whoever approves chooses who bears it: the
/// batch's mentor (taken off their next payout) or the company.
pub async fn approve(
    approver: &User,
    mut refund: Refund,
    borne_by: RefundBearer,
    mentor_assignment_id: Option<u64>,
) -> laravel::Result<Refund> {
    let Some(request_id) = refund.approval_request_id else {
        invalid!(refund => "This refund isn't waiting for approval.");
    };

    let mentor_assignment_id = match borne_by {
        RefundBearer::Company => None,
        RefundBearer::Mentor => {
            let enrolment = Billing::load(refund.enrolment_id).await?.enrolment;
            let assignment = match mentor_assignment_id {
                Some(id) => MentorAssignment::find(id).await?,
                None => None,
            };

            match assignment {
                Some(assignment) if assignment.batch_id == enrolment.batch_id => Some(assignment.id),
                _ => invalid!(mentor_assignment_id => "Choose one of this batch's mentors."),
            }
        }
    };

    db::transaction(async |_| {
        update!(refund {
            borne_by,
            mentor_assignment_id
        })
        .await?;

        crate::approvals::approve(approver, request_id).await
    })
    .await?;

    Refund::find_or_fail(refund.id).await
}

/// Issues the credit note once a refund is approved. Credit lands on the student's account at
/// once; a cash refund waits in refunds payable until it's paid. The refund comes off revenue
/// still deferred first, then off revenue already recognised.
pub async fn settle(refund_id: u64) -> laravel::Result<()> {
    let mut refund = Refund::find_or_fail(refund_id).await?;

    if refund.credit_note_number.is_some() {
        return Ok(());
    }

    let mut billing = Billing::load(refund.enrolment_id).await?;
    let net = refund.net_cents();
    let from_deferred = net.min(billing.invoice.deferred_revenue_cents().max(0));
    let from_revenue = net - from_deferred;
    let today: Date = laravel::time::today();
    let number = numbering::next(CREDIT_NOTE).await?;
    let memo = format!("Credit note {number} on {}", billing.invoice.number);

    let owed_to_student = match refund.settlement {
        RefundSettlement::StudentCredit => STUDENT_CREDIT,
        RefundSettlement::Cash => REFUNDS_PAYABLE,
    };

    ledger::post(
        Journal::for_batch(
            Basis::Accrual,
            "academy_credit_note",
            refund.id,
            today,
            &billing.batch,
            &memo,
        )
        .debit(DEFERRED_REVENUE, from_deferred)
        .debit(COURSE_REVENUE, from_revenue)
        .credit(owed_to_student, net),
    )
    .await?;

    if refund.settlement == RefundSettlement::StudentCredit {
        ledger::post(
            Journal::for_batch(
                Basis::Cash,
                "academy_credit_note",
                refund.id,
                today,
                &billing.batch,
                &memo,
            )
            .debit(COURSE_REVENUE, net)
            .credit(STUDENT_CREDIT, net),
        )
        .await?;

        create!(StudentCredit {
            student_id: billing.enrolment.student_id,
            amount_cents: net,
            source_type: "academy_refund",
            source_id: refund.id,
            memo: memo.clone(),
        })
        .await?;
    }

    let invoice = &mut billing.invoice;

    update!(invoice {
        revenue_cents: invoice.revenue_cents - net,
        revenue_billed_cents: invoice.revenue_billed_cents - from_deferred,
        revenue_recognised_cents: invoice.revenue_recognised_cents - from_revenue,
    })
    .await?;

    let settled_on = (refund.settlement == RefundSettlement::StudentCredit).then_some(today);

    update!(refund {
        approval_status: ApprovalStatus::Approved,
        credit_note_number: number,
        borne_by: refund.borne_by.unwrap_or(RefundBearer::Company),
        settled_on,
    })
    .await?;

    Ok(())
}

pub struct RefundPayout {
    pub paid_on: Date,
    pub bank_account_id: Option<u64>,
}

/// Pays an approved cash refund from a bank account, or from cash when no account is given.
pub async fn pay(user: &User, mut refund: Refund, payout: RefundPayout) -> laravel::Result<Refund> {
    if refund.approval_status != ApprovalStatus::Approved || refund.credit_note_number.is_none() {
        invalid!(refund => "Only an approved refund can be paid.");
    }

    if refund.settlement != RefundSettlement::Cash || refund.settled_on.is_some() {
        invalid!(refund => "This refund has nothing left to pay.");
    }

    let billing = Billing::load(refund.enrolment_id).await?;
    let unit = super::unit().await?;
    let net = refund.net_cents();
    let from: Account = match payout.bank_account_id {
        Some(bank) => Account::Bank(bank),
        None => Account::Key(CASH_ON_HAND),
    };
    let memo = format!("Refund {} paid", refund.credit_note_number.clone().unwrap_or_default());

    db::transaction(async |_| {
        let before = refund.clone();

        ledger::post(
            Journal::for_batch(
                Basis::Accrual,
                "academy_refund_payment",
                refund.id,
                payout.paid_on,
                &billing.batch,
                &memo,
            )
            .debit(REFUNDS_PAYABLE, net)
            .credit(from, net),
        )
        .await?;

        ledger::post(
            Journal::for_batch(
                Basis::Cash,
                "academy_refund_payment",
                refund.id,
                payout.paid_on,
                &billing.batch,
                &memo,
            )
            .debit(COURSE_REVENUE, net)
            .credit(from, net),
        )
        .await?;

        update!(refund {
            settled_on: payout.paid_on,
            paid_from_bank_account_id: payout.bank_account_id,
            paid_in_cash: payout.bank_account_id.is_none(),
        })
        .await?;

        audit::record(
            Some(user),
            Entry::new("academy.refund.paid", "academy_refund", refund.id)
                .unit(unit.id)
                .before(&before)
                .after(&refund),
        )
        .await?;

        Ok(refund)
    })
    .await
}

/// Course fees the student has paid on this enrolment, less refunds already asked for.
pub async fn refundable_cents(enrolment_id: u64) -> laravel::Result<i64> {
    let payments = Payment::query()
        .filter(Payment::enrolment_id.eq(enrolment_id))
        .get()
        .await?;
    let paid: i64 = payments.iter().map(Payment::revenue_cents).sum();

    let refunded: i64 = Refund::query()
        .filter(Refund::enrolment_id.eq(enrolment_id))
        .filter(Refund::approval_status.ne(ApprovalStatus::Rejected))
        .sum(Refund::amount_cents)
        .await?
        .unwrap_or(0);

    Ok((paid - refunded).max(0))
}
