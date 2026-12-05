use laravel::prelude::*;

use crate::approvals;
use crate::models::{ApprovalRequest, User};

#[laravel::input]
#[validate(authenticated)]
pub struct Rejection {
    #[validate(required, max_length(2000))]
    reason: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Resubmission {
    #[serde(default)]
    payload: Option<serde_json::Value>,
}

pub async fn approve(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Json<ApprovalRequest>> {
    Ok(Json(approvals::approve(&user, id).await?))
}

pub async fn reject(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<Rejection>,
) -> laravel::Result<Json<ApprovalRequest>> {
    Ok(Json(approvals::reject(&user, id, &form.reason).await?))
}

pub async fn resubmit(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<Resubmission>,
) -> laravel::Result<Json<ApprovalRequest>> {
    Ok(Json(approvals::resubmit(&user, id, form.payload).await?))
}
