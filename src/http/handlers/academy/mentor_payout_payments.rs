use laravel::prelude::*;
use laravel::time::civil::Date;

use super::authorize;
use crate::actions::academy::mentor_payouts;
use crate::models::academy::MentorPayout;
use crate::models::{Action, User};

#[laravel::input]
#[validate(authenticated)]
pub struct PayPayout {
    #[validate(required)]
    bank_account_id: u64,
    #[validate(required)]
    paid_on: Date,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mentor_payout: MentorPayout,
    Valid(input): Valid<PayPayout>,
) -> laravel::Result<Json<MentorPayout>> {
    authorize(&user, Action::Create).await?;

    Ok(Json(
        mentor_payouts::pay(&user, mentor_payout, input.bank_account_id, input.paid_on).await?,
    ))
}
