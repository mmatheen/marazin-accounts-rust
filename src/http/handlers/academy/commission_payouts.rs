use laravel::prelude::*;

use super::authorize;
use crate::actions::academy::commissions;
use crate::models::academy::{CommissionPayout, SalesTarget};
use crate::models::{Action, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CalculateCommission {
    #[validate(required, exists(SalesTarget::id))]
    sales_target_id: u64,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<CommissionPayout>>> {
    authorize(&user, Action::Edit).await?;

    Ok(Json(
        CommissionPayout::query()
            .order_by(CommissionPayout::id.desc())
            .limit(500)
            .get()
            .await?,
    ))
}

/// Works out the achievement and suggested commission for a target and sends it for approval.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<CalculateCommission>,
) -> laravel::Result<(StatusCode, Json<CommissionPayout>)> {
    authorize(&user, Action::Edit).await?;

    let target = SalesTarget::find_or_fail(input.sales_target_id).await?;

    Ok((StatusCode::CREATED, Json(commissions::calculate(&user, target).await?)))
}
