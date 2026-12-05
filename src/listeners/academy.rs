use laravel::db;
use laravel::event::{Event, listener};

use crate::actions::academy::approvals;
use crate::events::{ApprovalGranted, ApprovalRejected, EnrolmentDropped};
use crate::models::ApprovalRequest;

#[listener]
pub async fn apply_granted_academy_approval(event: Event<ApprovalGranted>) -> laravel::Result<()> {
    let request = ApprovalRequest::find_or_fail(event.approval_request_id).await?;

    Box::pin(db::transaction(async |_| approvals::granted(&request).await)).await
}

#[listener]
pub async fn mark_rejected_academy_approval(event: Event<ApprovalRejected>) -> laravel::Result<()> {
    let request = ApprovalRequest::find_or_fail(event.approval_request_id).await?;

    approvals::rejected(&request).await
}

// Delivery to management comes with the notifications module; log until then.
#[listener]
pub async fn notify_management_of_dropout(event: Event<EnrolmentDropped>) {
    tracing::warn!(
        enrolment = event.enrolment_id,
        uncollectable_cents = event.uncollectable_cents,
        "Academy dropout: balance flagged uncollectable"
    );
}
