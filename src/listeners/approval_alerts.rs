use laravel::event::{Event, listener};

use crate::events::ApprovalAwaiting;
use crate::models::{ApprovalRequest, ApprovalRuleLevel, RoleAssignment, User};
use crate::notifications::{ApprovalNeeded, Contact};

/// Pushes the request to the phone of everyone who can sign off the level it reached.
#[listener]
pub async fn push_awaiting_approval(event: Event<ApprovalAwaiting>) -> laravel::Result<()> {
    let request = ApprovalRequest::find_or_fail(event.approval_request_id).await?;
    let Some(rule_id) = request.approval_rule_id else {
        return Ok(());
    };
    let Some(level) = ApprovalRuleLevel::query()
        .filter(ApprovalRuleLevel::approval_rule_id.eq(rule_id) & ApprovalRuleLevel::level.eq(event.level))
        .first()
        .await?
    else {
        return Ok(());
    };

    let approver_ids = RoleAssignment::query()
        .filter(RoleAssignment::role_id.eq(level.role_id))
        .filter(
            RoleAssignment::business_unit_id.is_null() | RoleAssignment::business_unit_id.eq(request.business_unit_id),
        )
        .filter(RoleAssignment::user_id.ne(request.requested_by))
        .pluck(RoleAssignment::user_id)
        .await?;

    let mut contacts = Vec::new();
    for approver in User::find_many(approver_ids).await? {
        contacts.push(Contact::for_user(&approver).await?);
    }

    laravel::notification::to(contacts.as_slice())
        .queue(ApprovalNeeded {
            approval_request_id: request.id,
            summary: request.summary.clone(),
            amount: request.amount.clone(),
        })
        .await
}
