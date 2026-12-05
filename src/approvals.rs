//! The approval engine (spec section 3). A request matches the most specific active rule for its
//! transaction type, unit and amount; each level of that rule names the role that signs it off, in
//! order. Nothing should post until `ApprovalGranted` fires for the final level.

use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;

use crate::access;
use crate::audit::{self, Entry};
use crate::events::{ApprovalAwaiting, ApprovalGranted, ApprovalRejected};
use crate::models::{
    ApprovalAction, ApprovalRequest, ApprovalRule, ApprovalRuleLevel, ApprovalStatus, Decision, TransactionType, User,
};

/// What a module submits for approval.
pub struct NewApproval {
    pub transaction_type: TransactionType,
    pub business_unit_id: u64,
    pub amount: Decimal,
    pub subject_type: String,
    pub subject_id: Option<u64>,
    pub summary: String,
    pub payload: serde_json::Value,
}

/// Opens an approval request. When no rule covers the transaction (for example an expense under
/// the limit), the request is approved straight away and `ApprovalGranted` fires.
pub async fn submit(requester: &User, new: NewApproval) -> laravel::Result<ApprovalRequest> {
    db::transaction(async |_| {
        let rule = matching_rule(new.transaction_type, new.business_unit_id, &new.amount).await?;

        let total_levels = match &rule {
            Some(rule) => levels_of(rule.id).await?.len() as i32,
            None => 0,
        };

        let status = if total_levels == 0 {
            ApprovalStatus::Approved
        } else {
            ApprovalStatus::Pending
        };

        let request = create!(ApprovalRequest {
            transaction_type: new.transaction_type,
            business_unit_id: new.business_unit_id,
            amount: &new.amount,
            subject_type: &new.subject_type,
            subject_id: new.subject_id,
            summary: &new.summary,
            payload: &new.payload,
            approval_rule_id: rule.as_ref().map(|rule| rule.id),
            current_level: 1,
            total_levels,
            status,
            requested_by: requester.id,
            decided_at: (status == ApprovalStatus::Approved).then(laravel::now),
        })
        .await?;

        audit::record(
            Some(requester),
            Entry::new("approval.submitted", "approval_request", request.id)
                .unit(request.business_unit_id)
                .after(&request),
        )
        .await?;

        announce(&request).await?;

        Ok(request)
    })
    .await
}

/// Signs off the request's current level. The approver must hold that level's role in the
/// request's unit, and may not approve their own request.
pub async fn approve(approver: &User, request_id: u64) -> laravel::Result<ApprovalRequest> {
    db::transaction(async |_| {
        let mut request = lock_pending(request_id).await?;
        let before = request.clone();

        ensure_can_act(approver, &request).await?;

        record_action(&request, approver, Decision::Approved, None).await?;

        if request.current_level >= request.total_levels {
            update!(request {
                status: ApprovalStatus::Approved,
                decided_at: laravel::now(),
            })
            .await?;
        } else {
            update!(request {
                current_level: request.current_level + 1
            })
            .await?;
        }

        audit::record(
            Some(approver),
            Entry::new("approval.approved", "approval_request", request.id)
                .unit(request.business_unit_id)
                .before(&before)
                .after(&request),
        )
        .await?;

        announce(&request).await?;

        Ok(request)
    })
    .await
}

/// Rejects the request at its current level. A reason is required.
pub async fn reject(approver: &User, request_id: u64, reason: &str) -> laravel::Result<ApprovalRequest> {
    let reason = reason.trim();

    if reason.is_empty() {
        laravel::validation::invalid!(reason => "A reason is required to reject a request.");
    }

    db::transaction(async |_| {
        let mut request = lock_pending(request_id).await?;
        let before = request.clone();

        ensure_can_act(approver, &request).await?;

        record_action(&request, approver, Decision::Rejected, Some(reason)).await?;

        update!(request {
            status: ApprovalStatus::Rejected,
            decided_at: laravel::now(),
        })
        .await?;

        audit::record(
            Some(approver),
            Entry::new("approval.rejected", "approval_request", request.id)
                .unit(request.business_unit_id)
                .before(&before)
                .after(&request),
        )
        .await?;

        ApprovalRejected {
            approval_request_id: request.id,
            reason: reason.to_owned(),
        }
        .dispatch()
        .await?;

        Ok(request)
    })
    .await
}

/// Sends a rejected request back to the first level, optionally with a corrected payload.
pub async fn resubmit(
    requester: &User,
    request_id: u64,
    payload: Option<serde_json::Value>,
) -> laravel::Result<ApprovalRequest> {
    db::transaction(async |_| {
        let mut request = ApprovalRequest::query()
            .filter(ApprovalRequest::id.eq(request_id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        let before = request.clone();

        laravel::abort_unless(request.requested_by == requester.id, 403)?;
        laravel::abort_unless(request.status == ApprovalStatus::Rejected, 409)?;

        record_action(&request, requester, Decision::Resubmitted, None).await?;

        let payload = payload.unwrap_or_else(|| request.payload.clone());

        update!(request {
            status: ApprovalStatus::Pending,
            current_level: 1,
            payload,
            decided_at: None::<laravel::time::Timestamp>,
        })
        .await?;

        audit::record(
            Some(requester),
            Entry::new("approval.resubmitted", "approval_request", request.id)
                .unit(request.business_unit_id)
                .before(&before)
                .after(&request),
        )
        .await?;

        announce(&request).await?;

        Ok(request)
    })
    .await
}

/// Pending requests whose current level `user` can sign off, oldest first.
pub async fn awaiting(user: &User) -> laravel::Result<Vec<ApprovalRequest>> {
    let pending = ApprovalRequest::query()
        .filter(ApprovalRequest::status.eq(ApprovalStatus::Pending))
        .filter(ApprovalRequest::requested_by.ne(user.id))
        .order_by(ApprovalRequest::id.asc())
        .get()
        .await?;

    let mut actionable = Vec::new();

    for request in pending {
        if let Some(level) = current_level(&request).await?
            && access::holds_role(user.id, level.role_id, request.business_unit_id).await?
        {
            actionable.push(request);
        }
    }

    Ok(actionable)
}

async fn matching_rule(
    transaction_type: TransactionType,
    unit: u64,
    amount: &Decimal,
) -> laravel::Result<Option<ApprovalRule>> {
    let rules = ApprovalRule::query()
        .filter(ApprovalRule::transaction_type.eq(transaction_type))
        .filter(ApprovalRule::is_active.eq(true))
        .filter(ApprovalRule::business_unit_id.is_null() | ApprovalRule::business_unit_id.eq(unit))
        .order_by(ApprovalRule::id.asc())
        .get()
        .await?;

    // A rule for this unit wins over a company-wide one.
    let (specific, general): (Vec<_>, Vec<_>) = rules
        .into_iter()
        .filter(|rule| rule.covers(amount))
        .partition(|rule| rule.business_unit_id.is_some());

    Ok(specific.into_iter().next().or_else(|| general.into_iter().next()))
}

async fn levels_of(rule_id: u64) -> laravel::Result<Vec<ApprovalRuleLevel>> {
    ApprovalRuleLevel::query()
        .filter(ApprovalRuleLevel::approval_rule_id.eq(rule_id))
        .order_by(ApprovalRuleLevel::level.asc())
        .get()
        .await
}

async fn current_level(request: &ApprovalRequest) -> laravel::Result<Option<ApprovalRuleLevel>> {
    let Some(rule_id) = request.approval_rule_id else {
        return Ok(None);
    };

    Ok(levels_of(rule_id)
        .await?
        .into_iter()
        .nth((request.current_level - 1).max(0) as usize))
}

async fn lock_pending(request_id: u64) -> laravel::Result<ApprovalRequest> {
    let request = ApprovalRequest::query()
        .filter(ApprovalRequest::id.eq(request_id))
        .lock_for_update()
        .first_or_fail()
        .await?;

    if request.status != ApprovalStatus::Pending {
        return Err(laravel::abort_with(409, "This request is no longer pending."));
    }

    Ok(request)
}

async fn ensure_can_act(user: &User, request: &ApprovalRequest) -> laravel::Result<()> {
    if request.requested_by == user.id {
        return Err(laravel::abort_with(403, "You can't approve your own request."));
    }

    let level = current_level(request).await?.ok_or_else(|| laravel::abort(409))?;

    if !access::holds_role(user.id, level.role_id, request.business_unit_id).await? {
        return Err(laravel::abort_with(403, "This approval level belongs to another role."));
    }

    Ok(())
}

async fn record_action(
    request: &ApprovalRequest,
    user: &User,
    decision: Decision,
    reason: Option<&str>,
) -> laravel::Result<ApprovalAction> {
    create!(ApprovalAction {
        approval_request_id: request.id,
        level: request.current_level,
        user_id: user.id,
        decision,
        reason,
    })
    .await
}

async fn announce(request: &ApprovalRequest) -> laravel::Result<()> {
    match request.status {
        ApprovalStatus::Approved => {
            ApprovalGranted {
                approval_request_id: request.id,
            }
            .dispatch()
            .await?;
        }
        ApprovalStatus::Pending => {
            ApprovalAwaiting {
                approval_request_id: request.id,
                level: request.current_level,
            }
            .dispatch()
            .await?;
        }
        _ => {}
    }

    Ok(())
}
