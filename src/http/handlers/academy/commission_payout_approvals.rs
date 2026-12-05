use laravel::prelude::*;

use super::authorize;
use crate::actions::academy::commissions;
use crate::models::academy::CommissionPayout;
use crate::models::{Action, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CommissionApproval {
    /// The final commission when it differs from the suggestion.
    #[validate(min_value(0))]
    approved_cents: Option<i64>,
    #[validate(max_length(2000))]
    note: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    commission_payout: CommissionPayout,
    Valid(input): Valid<CommissionApproval>,
) -> laravel::Result<Json<CommissionPayout>> {
    authorize(&user, Action::Approve).await?;

    let payout = commissions::sign_off(&user, commission_payout, input.approved_cents, input.note).await?;

    Ok(Json(payout))
}
