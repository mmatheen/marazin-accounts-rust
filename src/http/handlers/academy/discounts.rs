use laravel::prelude::*;

use super::authorize;
use crate::actions::academy::discounts::{self, NewDiscount};
use crate::models::academy::{Discount, DiscountKind, Enrolment};
use crate::models::{Action, ApprovalStatus, User};

#[laravel::query]
#[derive(Default)]
pub struct DiscountFilters {
    pub enrolment_id: Option<u64>,
    pub kind: Option<DiscountKind>,
    pub approval_status: Option<ApprovalStatus>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RequestDiscount {
    #[validate(required, exists(Enrolment::id))]
    enrolment_id: u64,
    #[validate(not_one_of("batch_transfer"))]
    kind: DiscountKind,
    #[validate(required, max_length(2000))]
    description: String,
    #[validate(min_value(1))]
    amount_cents: i64,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<DiscountFilters>,
) -> laravel::Result<Json<Vec<Discount>>> {
    authorize(&user, Action::View).await?;

    let mut query = Discount::query();

    if let Some(enrolment) = filters.enrolment_id {
        query = query.filter(Discount::enrolment_id.eq(enrolment));
    }
    if let Some(kind) = filters.kind {
        query = query.filter(Discount::kind.eq(kind));
    }
    if let Some(status) = filters.approval_status {
        query = query.filter(Discount::approval_status.eq(status));
    }

    Ok(Json(query.order_by(Discount::id.desc()).limit(500).get().await?))
}

/// Requests a discount. It applies at once when no approval rule covers the amount, otherwise
/// when the final approver signs it off through `/api/approvals`.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<RequestDiscount>,
) -> laravel::Result<(StatusCode, Json<Discount>)> {
    authorize(&user, Action::Create).await?;

    let discount = discounts::request(
        &user,
        NewDiscount {
            enrolment_id: input.enrolment_id,
            kind: input.kind,
            description: input.description,
            amount_cents: input.amount_cents,
        },
    )
    .await?;

    Ok((StatusCode::CREATED, Json(discount)))
}
