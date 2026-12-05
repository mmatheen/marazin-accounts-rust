use laravel::db;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::access;
use crate::actions::banking::{self, PettyCount};
use crate::audit::{self, Entry};
use crate::models::{Action, Location, Module, MoneyAccount, PettyCashCount, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewCount {
    #[validate(required, exists(Location::id))]
    location_id: u64,
    #[validate(required)]
    counted_on: Date,
    #[validate(required, min_value(0))]
    counted_cents: i64,
    #[validate(max_length(2000))]
    notes: Option<String>,
}

/// Records a physical cash count; a difference is written off to cash over and short.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    money_account: MoneyAccount,
    Valid(input): Valid<NewCount>,
) -> laravel::Result<(StatusCode, Json<PettyCashCount>)> {
    access::authorize(
        &user,
        Module::Banking,
        Action::Create,
        Some(money_account.business_unit_id),
    )
    .await?;

    let count = db::transaction(async |_| {
        let count = Box::pin(banking::count_petty_cash(
            &money_account,
            PettyCount {
                location_id: input.location_id,
                counted_on: input.counted_on,
                counted_cents: input.counted_cents,
                notes: input.notes.clone(),
                counted_by_id: Some(user.id),
            },
        ))
        .await?;

        audit::record(
            Some(&user),
            Entry::new("petty_cash.counted", "petty_cash_count", count.id)
                .unit(money_account.business_unit_id)
                .after(&count),
        )
        .await?;

        Ok(count)
    })
    .await?;

    Ok((StatusCode::CREATED, Json(count)))
}
