use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::access::{self, UnitAccess};
use crate::actions::banking::{self, NewTransfer};
use crate::models::{Action, FundTransfer, Location, Module, MoneyAccount, TransferStatus, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewFundTransfer {
    #[validate(required, exists(MoneyAccount::id))]
    from_money_account_id: u64,
    #[validate(required, exists(MoneyAccount::id), different(from_money_account_id))]
    to_money_account_id: u64,
    #[validate(required, exists(Location::id))]
    location_id: u64,
    #[validate(required)]
    transferred_on: Date,
    #[validate(required, min_value(1))]
    amount_cents: i64,
    #[validate(max_length(100))]
    reference: Option<String>,
    #[validate(max_length(255))]
    memo: Option<String>,
}

#[derive(Serialize)]
pub struct TransferResponse {
    transfer: FundTransfer,
    approval_request_id: u64,
}

impl TransferResponse {
    pub fn new(transfer: FundTransfer, approval_request_id: u64) -> Self {
        Self {
            transfer,
            approval_request_id,
        }
    }

    pub fn status(&self) -> TransferStatus {
        self.transfer.status
    }
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Paginator<FundTransfer>>> {
    let units = access::units_for(&user, Module::Banking, Action::View).await?;
    laravel::abort_if(units.is_empty(), 403)?;

    let mut query = FundTransfer::query();
    if let UnitAccess::Only(ids) = units {
        let accounts: Vec<u64> = MoneyAccount::query()
            .filter(MoneyAccount::business_unit_id.is_in(ids))
            .get()
            .await?
            .iter()
            .map(|account| account.id)
            .collect();
        query = query.filter(
            FundTransfer::from_money_account_id.is_in(accounts.clone())
                | FundTransfer::to_money_account_id.is_in(accounts),
        );
    }

    Ok(Json(
        query
            .order_by(FundTransfer::transferred_on.desc())
            .order_by(FundTransfer::id.desc())
            .paginate(50)
            .await?,
    ))
}

/// Sends a transfer for approval; it posts once approved.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewFundTransfer>,
) -> laravel::Result<(StatusCode, Json<TransferResponse>)> {
    let from = MoneyAccount::find_or_fail(input.from_money_account_id).await?;
    access::authorize(&user, Module::Banking, Action::Create, Some(from.business_unit_id)).await?;

    let (transfer, request) = Box::pin(banking::request_transfer(
        &user,
        NewTransfer {
            from_money_account_id: input.from_money_account_id,
            to_money_account_id: input.to_money_account_id,
            location_id: input.location_id,
            transferred_on: input.transferred_on,
            amount_cents: input.amount_cents,
            reference: input.reference,
            memo: input.memo,
        },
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
