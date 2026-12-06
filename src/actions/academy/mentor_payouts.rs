//! Mentor payouts (spec 5.7). Each payout pays what the assignment has earned to date less what
//! earlier payouts already covered, so refunds and late collections settle on the next payout.

use laravel::db::{self, Json};
use laravel::model::{create, update};
use laravel::time::civil::Date;
use laravel::validation::invalid;

use super::approvals::{self, MENTOR_PAYOUT, MENTOR_TIMESHEET, Submission};
use super::collections::{self, Collections};
use super::ledger::{self, Account, Journal, MENTOR_EXPENSE, MENTOR_PAYABLE};
use super::{months_through, share};
use crate::audit::{self, Entry};
use crate::models::Basis;
use crate::models::academy::{
    Batch, Enrolment, EnrolmentStatus, Invoice, Mentor, MentorAssignment, MentorKind, MentorPayout, MentorTimesheet,
    PaymentModel, PayoutChannel, PayoutStatement, PayoutTiming, Refund, RefundBearer,
};
use crate::models::{ApprovalStatus, TransactionType, User};

/// Works out the next payout for an assignment, up to and including `through`, and sends it for
/// approval. Staff mentors are paid through payroll (decision 3, agreed 2026-12-06); the payout then
/// waits for the payroll run to pick it up instead of being paid here.
pub async fn calculate(user: &User, assignment: MentorAssignment, through: Date) -> laravel::Result<MentorPayout> {
    let waiting = MentorPayout::query()
        .filter(MentorPayout::mentor_assignment_id.eq(assignment.id))
        .filter(MentorPayout::approval_status.eq(ApprovalStatus::Pending))
        .exists()
        .await?;

    if waiting {
        invalid!(assignment => "A payout for this assignment is already waiting for approval.");
    }

    let batch = Batch::find_or_fail(assignment.batch_id).await?;
    let mentor = Mentor::find_or_fail(assignment.mentor_id).await?;
    let collections = collections::for_batch(batch.id, collections::beginning(), through).await?;
    let students = head_count(&batch).await?;
    let minutes = approved_minutes(&assignment, through).await?;

    let earned = earned_to_date(&assignment, &batch, through, collections, students, minutes).await?;
    let previously_paid: i64 = MentorPayout::query()
        .filter(MentorPayout::mentor_assignment_id.eq(assignment.id))
        .filter(MentorPayout::approval_status.ne(ApprovalStatus::Rejected))
        .sum(MentorPayout::gross_cents)
        .await?
        .unwrap_or(0);
    let gross = (earned - previously_paid).max(0);

    let (refund_ids, refunds_deducted) = refunds_to_recover(&assignment, through, gross).await?;

    let channel = match mentor.kind {
        MentorKind::Staff => PayoutChannel::Payroll,
        MentorKind::Contract => PayoutChannel::Payout,
    };

    let statement = PayoutStatement {
        batch_code: batch.code.clone(),
        mentor_name: mentor.name.clone(),
        model: assignment.model,
        students,
        collections_cents: collections.collected_cents,
        refunds_cents: collections.refunded_cents,
        approved_minutes: minutes,
        refund_ids_deducted: refund_ids,
    };

    let unit = super::unit().await?;

    let payout = db::transaction(async |_| {
        let mut payout = create!(MentorPayout {
            mentor_assignment_id: assignment.id,
            through_on: through,
            channel,
            earned_to_date_cents: earned,
            previously_paid_cents: previously_paid,
            gross_cents: gross,
            refunds_deducted_cents: refunds_deducted,
            amount_cents: gross - refunds_deducted,
            statement: Json(statement.clone()),
        })
        .await?;

        let request = approvals::submit(
            user,
            Submission {
                transaction_type: TransactionType::MentorPayout,
                subject_type: MENTOR_PAYOUT,
                subject_id: payout.id,
                amount_cents: payout.amount_cents,
                summary: format!(
                    "{} for {} through {through}: {}",
                    mentor.name,
                    batch.code,
                    super::lkr(payout.amount_cents)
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
            Entry::new("academy.mentor_payout.calculated", "academy_mentor_payout", payout.id)
                .unit(unit.id)
                .after(&payout),
        )
        .await?;

        Ok(payout)
    })
    .await?;

    MentorPayout::find_or_fail(payout.id).await
}

/// Books an approved payout and marks the mentor-borne refunds it recovered.
pub async fn approve(payout_id: u64) -> laravel::Result<()> {
    let mut payout = MentorPayout::find_or_fail(payout_id).await?;

    if payout.approval_status == ApprovalStatus::Approved {
        return Ok(());
    }

    let assignment = MentorAssignment::find_or_fail(payout.mentor_assignment_id).await?;
    let batch = Batch::find_or_fail(assignment.batch_id).await?;

    update!(Refund::query().filter(Refund::id.is_in(payout.statement.refund_ids_deducted.clone())) {
        mentor_payout_id: payout.id,
    })
    .await?;

    if payout.channel == PayoutChannel::Payout {
        ledger::post(
            Journal::for_batch(
                Basis::Accrual,
                "academy_mentor_payout",
                payout.id,
                payout.through_on,
                &batch,
                format!("Mentor payout {} for {}", payout.id, batch.code),
            )
            .debit(MENTOR_EXPENSE, payout.amount_cents)
            .credit(MENTOR_PAYABLE, payout.amount_cents),
        )
        .await?;
    }

    update!(payout {
        approval_status: ApprovalStatus::Approved
    })
    .await?;

    Ok(())
}

/// Pays an approved contract-mentor payout from a bank account.
pub async fn pay(
    user: &User,
    mut payout: MentorPayout,
    bank_account_id: u64,
    paid_on: Date,
) -> laravel::Result<MentorPayout> {
    if payout.approval_status != ApprovalStatus::Approved || payout.paid_on.is_some() {
        invalid!(payout => "Only an approved, unpaid payout can be paid.");
    }

    if payout.channel != PayoutChannel::Payout {
        invalid!(payout => "Staff mentors are paid through payroll.");
    }

    let assignment = MentorAssignment::find_or_fail(payout.mentor_assignment_id).await?;
    let batch = Batch::find_or_fail(assignment.batch_id).await?;
    let unit = super::unit().await?;
    let memo = format!("Mentor payout {} paid", payout.id);

    db::transaction(async |_| {
        let before = payout.clone();

        ledger::post(
            Journal::for_batch(
                Basis::Accrual,
                "academy_mentor_payment",
                payout.id,
                paid_on,
                &batch,
                &memo,
            )
            .debit(MENTOR_PAYABLE, payout.amount_cents)
            .credit(Account::Bank(bank_account_id), payout.amount_cents),
        )
        .await?;

        ledger::post(
            Journal::for_batch(Basis::Cash, "academy_mentor_payment", payout.id, paid_on, &batch, &memo)
                .debit(MENTOR_EXPENSE, payout.amount_cents)
                .credit(Account::Bank(bank_account_id), payout.amount_cents),
        )
        .await?;

        update!(payout {
            paid_on,
            paid_from_bank_account_id: bank_account_id
        })
        .await?;

        audit::record(
            Some(user),
            Entry::new("academy.mentor_payout.paid", "academy_mentor_payout", payout.id)
                .unit(unit.id)
                .before(&before)
                .after(&payout),
        )
        .await?;

        Ok(payout)
    })
    .await
}

pub struct NewTimesheet {
    pub worked_on: Date,
    pub minutes: i32,
    pub notes: Option<String>,
}

/// Records hours for an hourly assignment and sends them to a manager for approval.
pub async fn submit_timesheet(
    user: &User,
    assignment: &MentorAssignment,
    new: NewTimesheet,
) -> laravel::Result<MentorTimesheet> {
    if assignment.model != PaymentModel::Hourly {
        invalid!(assignment => "Only hourly assignments take timesheets.");
    }

    let unit = super::unit().await?;

    let timesheet = db::transaction(async |_| {
        let mut timesheet = create!(MentorTimesheet {
            mentor_assignment_id: assignment.id,
            worked_on: new.worked_on,
            minutes: new.minutes,
            notes: new.notes.clone(),
            submitted_by: user.id,
        })
        .await?;

        let request = approvals::submit(
            user,
            Submission {
                transaction_type: TransactionType::MentorTimesheet,
                subject_type: MENTOR_TIMESHEET,
                subject_id: timesheet.id,
                amount_cents: share(i64::from(timesheet.minutes), assignment.amount_cents, 60),
                summary: format!("{} minutes on {}", timesheet.minutes, timesheet.worked_on),
                payload: serde_json::to_value(&timesheet)?,
            },
        )
        .await?;

        update!(timesheet {
            approval_request_id: request.id
        })
        .await?;

        audit::record(
            Some(user),
            Entry::new("academy.timesheet.submitted", "academy_mentor_timesheet", timesheet.id)
                .unit(unit.id)
                .after(&timesheet),
        )
        .await?;

        Ok(timesheet)
    })
    .await?;

    MentorTimesheet::find_or_fail(timesheet.id).await
}

pub async fn approve_timesheet(timesheet_id: u64) -> laravel::Result<()> {
    update!(MentorTimesheet::query().filter(MentorTimesheet::id.eq(timesheet_id)) {
        approval_status: ApprovalStatus::Approved,
    })
    .await?;

    Ok(())
}

async fn earned_to_date(
    assignment: &MentorAssignment,
    batch: &Batch,
    through: Date,
    collections: Collections,
    students: i64,
    minutes: i64,
) -> laravel::Result<i64> {
    let earned = match assignment.model {
        PaymentModel::RevenueShare if assignment.timing == PayoutTiming::BatchEnd && through < batch.ends_on => 0,
        PaymentModel::RevenueShare => share(collections.net_cents().max(0), i64::from(assignment.rate_bps), 10_000),
        PaymentModel::Hourly => share(minutes, assignment.amount_cents, 60),
        PaymentModel::Fixed => {
            let (done, of) = progress(assignment.timing, batch, through, collections).await?;
            share(assignment.amount_cents, done, of)
        }
        PaymentModel::PerHead => {
            let (done, of) = progress(assignment.timing, batch, through, collections).await?;
            share(assignment.amount_cents * students, done, of)
        }
    };

    Ok(earned)
}

/// How far through a fixed or per-head amount the mentor has earned, as a fraction: by months
/// taught, all at the end of the batch, or in step with the batch's collections.
async fn progress(
    timing: PayoutTiming,
    batch: &Batch,
    through: Date,
    collections: Collections,
) -> laravel::Result<(i64, i64)> {
    let fraction = match timing {
        PayoutTiming::Monthly => {
            let months = i64::from(batch.revenue_months.max(1));
            (i64::from(months_through(batch.starts_on, through)).min(months), months)
        }
        PayoutTiming::BatchEnd => (i64::from(through >= batch.ends_on), 1),
        PayoutTiming::OnCollection => {
            let enrolment_ids = Enrolment::query()
                .filter(Enrolment::batch_id.eq(batch.id))
                .pluck(Enrolment::id)
                .await?;
            let billed: i64 = Invoice::query()
                .filter(Invoice::enrolment_id.is_in(enrolment_ids))
                .sum(Invoice::revenue_cents)
                .await?
                .unwrap_or(0);

            (collections.net_cents().clamp(0, billed.max(0)), billed.max(1))
        }
    };

    Ok(fraction)
}

/// Students taught in the batch: everyone enrolled except those who dropped or moved out.
async fn head_count(batch: &Batch) -> laravel::Result<i64> {
    let count = Enrolment::query()
        .filter(Enrolment::batch_id.eq(batch.id))
        .filter(Enrolment::status.is_in([EnrolmentStatus::Active, EnrolmentStatus::Completed]))
        .count()
        .await?;

    Ok(count as i64)
}

async fn approved_minutes(assignment: &MentorAssignment, through: Date) -> laravel::Result<i64> {
    let minutes: Option<i64> = MentorTimesheet::query()
        .filter(MentorTimesheet::mentor_assignment_id.eq(assignment.id))
        .filter(MentorTimesheet::approval_status.eq(ApprovalStatus::Approved))
        .filter(MentorTimesheet::worked_on.le(through))
        .sum(MentorTimesheet::minutes)
        .await?;

    Ok(minutes.unwrap_or(0))
}

/// Settled refunds the approver put on this mentor and no payout has recovered yet, oldest first,
/// as many as this payout can cover. The rest wait for the next one.
async fn refunds_to_recover(
    assignment: &MentorAssignment,
    through: Date,
    gross: i64,
) -> laravel::Result<(Vec<u64>, i64)> {
    let refunds = Refund::query()
        .filter(Refund::mentor_assignment_id.eq(assignment.id))
        .filter(Refund::borne_by.eq(RefundBearer::Mentor))
        .filter(Refund::approval_status.eq(ApprovalStatus::Approved))
        .filter(Refund::mentor_payout_id.is_null())
        .filter(Refund::settled_on.le(through))
        .order_by(Refund::id.asc())
        .get()
        .await?;

    let mut ids = Vec::new();
    let mut total = 0;

    for refund in refunds {
        if total + refund.net_cents() > gross {
            break;
        }

        total += refund.net_cents();
        ids.push(refund.id);
    }

    Ok((ids, total))
}
