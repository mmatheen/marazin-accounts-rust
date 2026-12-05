use laravel::event::{Event, listener};

use crate::actions::payroll::approvals;
use crate::events::{ApprovalGranted, ApprovalRejected};
use crate::models::ApprovalRequest;

#[listener]
pub async fn apply_granted_payroll_approval(event: Event<ApprovalGranted>) -> laravel::Result<()> {
    let request = ApprovalRequest::find_or_fail(event.approval_request_id).await?;
    approvals::apply(&request, true, None).await
}

#[listener]
pub async fn apply_rejected_payroll_approval(event: Event<ApprovalRejected>) -> laravel::Result<()> {
    let request = ApprovalRequest::find_or_fail(event.approval_request_id).await?;
    approvals::apply(&request, false, Some(&event.reason)).await
}
