use laravel::prelude::*;

use super::authorize;
use crate::actions::academy::cash;
use crate::models::academy::CashHandover;
use crate::models::{Action, User};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    cash_handover: CashHandover,
) -> laravel::Result<Json<CashHandover>> {
    authorize(&user, Action::Create).await?;

    Ok(Json(cash::acknowledge(&user, cash_handover).await?))
}
