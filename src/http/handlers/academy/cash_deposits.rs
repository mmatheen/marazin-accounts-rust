use laravel::prelude::*;
use laravel::time::civil::Date;

use super::authorize;
use crate::actions::academy::cash::{self, Deposit};
use crate::models::academy::CashHandover;
use crate::models::{Action, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewDeposit {
    #[validate(required)]
    bank_account_id: u64,
    #[validate(required)]
    deposited_on: Date,
    #[validate(max_length(255))]
    reference: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    cash_handover: CashHandover,
    Valid(input): Valid<NewDeposit>,
) -> laravel::Result<Json<CashHandover>> {
    authorize(&user, Action::Create).await?;

    let handover = cash::deposit(
        &user,
        cash_handover,
        Deposit {
            bank_account_id: input.bank_account_id,
            deposited_on: input.deposited_on,
            reference: input.reference,
        },
    )
    .await?;

    Ok(Json(handover))
}
