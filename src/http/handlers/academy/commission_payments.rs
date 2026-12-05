use laravel::prelude::*;
use laravel::time::civil::Date;

use super::authorize;
use crate::actions::academy::commissions;
use crate::models::academy::CommissionPayout;
use crate::models::{Action, User};

#[laravel::input]
#[validate(authenticated)]
pub struct PayCommission {
    #[validate(required)]
    bank_account_id: u64,
    #[validate(required)]
    paid_on: Date,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    commission_payout: CommissionPayout,
    Valid(input): Valid<PayCommission>,
) -> laravel::Result<Json<CommissionPayout>> {
    authorize(&user, Action::Create).await?;

    Ok(Json(
        commissions::pay(&user, commission_payout, input.bank_account_id, input.paid_on).await?,
    ))
}
