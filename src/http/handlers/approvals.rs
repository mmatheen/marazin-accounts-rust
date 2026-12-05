use laravel::prelude::*;

use crate::approvals;
use crate::models::{ApprovalRequest, User};

/// Requests waiting on the signed-in user, for the mobile approvals inbox.
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<ApprovalRequest>>> {
    Ok(Json(approvals::awaiting(&user).await?))
}
