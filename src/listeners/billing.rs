use laravel::event::{Event, listener};
use laravel::model::update;

use crate::actions::billing;
use crate::events::{ApprovalGranted, ApprovalRejected};
use crate::models::{ApprovalRequest, ClientRefund, Quotation, QuotationStatus, RefundStatus};

#[listener]
pub async fn apply_approved_billing_request(event: Event<ApprovalGranted>) -> laravel::Result<()> {
    let request = ApprovalRequest::find_or_fail(event.approval_request_id).await?;
    let Some(subject_id) = request.subject_id else {
        return Ok(());
    };

    match request.subject_type.as_str() {
        "quotation" => {
            let mut quotation = Quotation::find_or_fail(subject_id).await?;
            update!(quotation {
                status: QuotationStatus::Approved
            })
            .await?;
        }
        "client_refund" => {
            let refund = ClientRefund::find_or_fail(subject_id).await?;
            Box::pin(billing::pay_refund(refund)).await?;
        }
        _ => {}
    }

    Ok(())
}

#[listener]
pub async fn mark_rejected_billing_request(event: Event<ApprovalRejected>) -> laravel::Result<()> {
    let request = ApprovalRequest::find_or_fail(event.approval_request_id).await?;
    let Some(subject_id) = request.subject_id else {
        return Ok(());
    };

    match request.subject_type.as_str() {
        "quotation" => {
            let mut quotation = Quotation::find_or_fail(subject_id).await?;
            update!(quotation {
                status: QuotationStatus::Rejected
            })
            .await?;
        }
        "client_refund" => {
            let mut refund = ClientRefund::find_or_fail(subject_id).await?;
            update!(refund {
                status: RefundStatus::Rejected
            })
            .await?;
        }
        _ => {}
    }

    Ok(())
}
