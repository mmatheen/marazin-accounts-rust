//! Sends Academy requests through the shared approval engine and acts on its outcome.

use laravel::numeric::Decimal;

use crate::approvals::{self, NewApproval};
use crate::models::{ApprovalRequest, TransactionType, User};

pub const DISCOUNT: &str = "academy_discount";
pub const REFUND: &str = "academy_refund";
pub const MENTOR_PAYOUT: &str = "academy_mentor_payout";
pub const MENTOR_TIMESHEET: &str = "academy_mentor_timesheet";
pub const COMMISSION: &str = "academy_commission_payout";

pub struct Submission<'a> {
    pub transaction_type: TransactionType,
    pub subject_type: &'a str,
    pub subject_id: u64,
    pub amount_cents: i64,
    pub summary: String,
    pub payload: serde_json::Value,
}

/// Opens an approval request for an Academy record. The engine fires `ApprovalGranted` once the
/// final level signs off (straight away when no rule covers the amount), which the Academy's
/// listener turns into the posting.
pub async fn submit(requester: &User, submission: Submission<'_>) -> laravel::Result<ApprovalRequest> {
    let unit = super::unit().await?;

    approvals::submit(
        requester,
        NewApproval {
            transaction_type: submission.transaction_type,
            business_unit_id: unit.id,
            amount: Decimal::from(submission.amount_cents) / Decimal::from(100),
            subject_type: submission.subject_type.to_owned(),
            subject_id: Some(submission.subject_id),
            summary: submission.summary,
            payload: submission.payload,
        },
    )
    .await
}

/// Applies a granted request to the Academy record it names.
pub async fn granted(request: &ApprovalRequest) -> laravel::Result<()> {
    let Some(id) = request.subject_id else {
        return Ok(());
    };

    match request.subject_type.as_str() {
        DISCOUNT => super::discounts::apply(id).await,
        REFUND => super::refunds::settle(id).await,
        MENTOR_PAYOUT => super::mentor_payouts::approve(id).await,
        MENTOR_TIMESHEET => super::mentor_payouts::approve_timesheet(id).await,
        COMMISSION => super::commissions::approve(id).await,
        _ => Ok(()),
    }
}

/// Marks the Academy record a rejected request names as rejected.
pub async fn rejected(request: &ApprovalRequest) -> laravel::Result<()> {
    use laravel::model::update;

    use crate::models::ApprovalStatus;
    use crate::models::academy::{CommissionPayout, Discount, MentorPayout, MentorTimesheet, Refund};

    let Some(id) = request.subject_id else {
        return Ok(());
    };
    let status = ApprovalStatus::Rejected;

    match request.subject_type.as_str() {
        DISCOUNT => update!(Discount::query().filter(Discount::id.eq(id)) { approval_status: status }).await?,
        REFUND => update!(Refund::query().filter(Refund::id.eq(id)) { approval_status: status }).await?,
        MENTOR_PAYOUT => {
            update!(MentorPayout::query().filter(MentorPayout::id.eq(id)) { approval_status: status }).await?
        }
        MENTOR_TIMESHEET => {
            update!(MentorTimesheet::query().filter(MentorTimesheet::id.eq(id)) { approval_status: status }).await?
        }
        COMMISSION => {
            update!(CommissionPayout::query().filter(CommissionPayout::id.eq(id)) { approval_status: status }).await?
        }
        _ => 0,
    };

    Ok(())
}
