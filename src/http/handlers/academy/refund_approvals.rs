use laravel::prelude::*;

use super::authorize;
use crate::actions::academy::refunds;
use crate::models::academy::{Refund, RefundBearer};
use crate::models::{Action, User};

#[laravel::input]
#[validate(authenticated)]
pub struct RefundApproval {
    borne_by: RefundBearer,
    #[validate(required_if(borne_by, "mentor"))]
    mentor_assignment_id: Option<u64>,
}

/// Approves the refund's current level and records who bears it (spec 5.6). Rejections go through
/// `/api/approvals/{id}/reject` like any other request.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    refund: Refund,
    Valid(input): Valid<RefundApproval>,
) -> laravel::Result<Json<Refund>> {
    authorize(&user, Action::Approve).await?;

    Ok(Json(
        refunds::approve(&user, refund, input.borne_by, input.mentor_assignment_id).await?,
    ))
}
