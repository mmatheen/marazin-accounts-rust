use laravel::prelude::*;
use laravel::time::civil::Date;

use super::fund_transfers::TransferResponse;
use crate::access;
use crate::actions::banking;
use crate::models::{Action, Location, Module, MoneyAccount, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewTopUp {
    #[validate(required, exists(MoneyAccount::id))]
    from_money_account_id: u64,
    #[validate(required, exists(Location::id))]
    location_id: u64,
    #[validate(required)]
    transferred_on: Date,
}

/// Brings a petty cash box back to its float with a transfer from a bank account.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    money_account: MoneyAccount,
    Valid(input): Valid<NewTopUp>,
) -> laravel::Result<(StatusCode, Json<TransferResponse>)> {
    access::authorize(
        &user,
        Module::Banking,
        Action::Create,
        Some(money_account.business_unit_id),
    )
    .await?;

    let (transfer, request) = Box::pin(banking::request_top_up(
        &user,
        &money_account,
        input.from_money_account_id,
        input.location_id,
        input.transferred_on,
    ))
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(TransferResponse::new(
            transfer.fresh().await?.unwrap_or(transfer),
            request.id,
        )),
    ))
}
