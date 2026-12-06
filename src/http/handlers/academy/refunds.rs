use laravel::prelude::*;

use super::authorize;
use crate::actions::academy::refunds::{self, NewRefund};
use crate::models::academy::{Enrolment, Refund, RefundSettlement};
use crate::models::{Action, ApprovalStatus, User};

#[laravel::query]
#[derive(Default)]
pub struct RefundFilters {
    pub enrolment_id: Option<u64>,
    pub approval_status: Option<ApprovalStatus>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RequestRefund {
    #[validate(required, exists(Enrolment::id))]
    enrolment_id: u64,
    #[validate(min_value(1))]
    amount_cents: i64,
    #[serde(default)]
    #[validate(min_value(0))]
    admin_deduction_cents: i64,
    settlement: RefundSettlement,
    #[validate(required, max_length(2000))]
    reason: String,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<RefundFilters>,
) -> laravel::Result<Json<Vec<Refund>>> {
    authorize(&user, Action::View).await?;

    let mut query = Refund::query();

    if let Some(enrolment) = filters.enrolment_id {
        query = query.filter(Refund::enrolment_id.eq(enrolment));
    }
    if let Some(status) = filters.approval_status {
        query = query.filter(Refund::approval_status.eq(status));
    }

    Ok(Json(query.order_by(Refund::id.desc()).limit(500).get().await?))
}

pub async fn show(Authenticated(user): Authenticated<User>, refund: Refund) -> laravel::Result<Json<Refund>> {
    authorize(&user, Action::View).await?;

    Ok(Json(refund))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<RequestRefund>,
) -> laravel::Result<(StatusCode, Json<Refund>)> {
    authorize(&user, Action::Create).await?;

    let refund = refunds::request(
        &user,
        NewRefund {
            enrolment_id: input.enrolment_id,
            amount_cents: input.amount_cents,
            admin_deduction_cents: input.admin_deduction_cents,
            settlement: input.settlement,
            reason: input.reason,
        },
    )
    .await?;

    Ok((StatusCode::CREATED, Json(refund)))
}
