use laravel::event::{Event, listener};
use laravel::model::update;

use crate::actions::banking;
use crate::events::{ApprovalGranted, ApprovalRejected};
use crate::models::{ApprovalRequest, FundTransfer, TransferStatus};

async fn transfer_for(approval_request_id: u64) -> laravel::Result<Option<FundTransfer>> {
    let request = ApprovalRequest::find_or_fail(approval_request_id).await?;
    match (request.subject_type.as_str(), request.subject_id) {
        ("fund_transfer", Some(id)) => FundTransfer::find(id).await,
        _ => Ok(None),
    }
}

#[listener]
pub async fn complete_approved_transfer(event: Event<ApprovalGranted>) -> laravel::Result<()> {
    if let Some(transfer) = transfer_for(event.approval_request_id).await? {
        Box::pin(banking::complete_transfer(transfer)).await?;
    }
    Ok(())
}

#[listener]
pub async fn mark_rejected_transfer(event: Event<ApprovalRejected>) -> laravel::Result<()> {
    if let Some(mut transfer) = transfer_for(event.approval_request_id).await?
        && transfer.status == TransferStatus::PendingApproval
    {
        update!(transfer {
            status: TransferStatus::Rejected
        })
        .await?;
    }
    Ok(())
}
