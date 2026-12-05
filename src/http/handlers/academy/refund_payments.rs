use laravel::prelude::*;
use laravel::time::civil::Date;

use super::authorize;
use crate::actions::academy::refunds::{self, RefundPayout};
use crate::models::academy::Refund;
use crate::models::{Action, User};

#[laravel::input]
#[validate(authenticated)]
pub struct PayRefund {
    #[validate(required)]
    paid_on: Date,
    /// The bank account it's paid from; cash when left out.
    bank_account_id: Option<u64>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    refund: Refund,
    Valid(input): Valid<PayRefund>,
) -> laravel::Result<Json<Refund>> {
    authorize(&user, Action::Create).await?;

    let refund = refunds::pay(
        &user,
        refund,
        RefundPayout {
            paid_on: input.paid_on,
            bank_account_id: input.bank_account_id,
        },
    )
    .await?;

    Ok(Json(refund))
}
