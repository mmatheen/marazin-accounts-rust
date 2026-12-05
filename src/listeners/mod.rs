pub mod academy;
mod approval_alerts;
pub mod banking;
pub mod billing;
pub mod ledger;
mod payroll;
pub mod purchases;

use laravel::event::{Event, listener};

use crate::events::{ApprovalAwaiting, ApprovalRejected};

// Delivery (mobile push, SMS, email) comes with the notifications module; log until then.
#[listener]
pub async fn log_awaiting_approval(event: Event<ApprovalAwaiting>) {
    tracing::info!(
        request = event.approval_request_id,
        level = event.level,
        "Approval awaiting"
    );
}

#[listener]
pub async fn log_rejected_approval(event: Event<ApprovalRejected>) {
    tracing::info!(request = event.approval_request_id, reason = %event.reason, "Approval rejected");
}
