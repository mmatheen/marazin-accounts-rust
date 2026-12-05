use laravel::event::{Event, listener};
use laravel::model::update;

use crate::actions::purchases;
use crate::events::{ApprovalGranted, ApprovalRejected};
use crate::models::{ApprovalRequest, Bill, BillStatus};

#[listener]
pub async fn post_approved_bill(event: Event<ApprovalGranted>) -> laravel::Result<()> {
    let request = ApprovalRequest::find_or_fail(event.approval_request_id).await?;
    if request.subject_type != "bill" {
        return Ok(());
    }
    let Some(bill_id) = request.subject_id else {
        return Ok(());
    };

    let bill = Bill::find_or_fail(bill_id).await?;
    Box::pin(purchases::post_bill(bill)).await?;

    Ok(())
}

#[listener]
pub async fn mark_rejected_bill(event: Event<ApprovalRejected>) -> laravel::Result<()> {
    let request = ApprovalRequest::find_or_fail(event.approval_request_id).await?;
    if request.subject_type != "bill" {
        return Ok(());
    }
    let Some(bill_id) = request.subject_id else {
        return Ok(());
    };

    let mut bill = Bill::find_or_fail(bill_id).await?;
    if bill.status == BillStatus::PendingApproval {
        update!(bill {
            status: BillStatus::Rejected
        })
        .await?;
    }

    Ok(())
}
