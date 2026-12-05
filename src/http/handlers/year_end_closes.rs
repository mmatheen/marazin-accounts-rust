use laravel::db;
use laravel::prelude::*;

use super::period_closes::PeriodInput;
use crate::access;
use crate::actions::ledger;
use crate::audit::{self, Entry};
use crate::models::{Action, LedgerPeriod, Module, User};

/// Closes all twelve months of the financial year that contains `month`.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<PeriodInput>,
) -> laravel::Result<(StatusCode, Json<Vec<LedgerPeriod>>)> {
    access::authorize(&user, Module::Ledger, Action::Approve, Some(input.business_unit_id)).await?;

    let periods = db::transaction(async |_| {
        let periods = ledger::close_year(input.business_unit_id, input.month, Some(user.id)).await?;

        audit::record(
            Some(&user),
            Entry::new("ledger_year.closed", "business_unit", input.business_unit_id)
                .unit(input.business_unit_id)
                .after(&periods),
        )
        .await?;

        Ok(periods)
    })
    .await?;

    Ok((StatusCode::CREATED, Json(periods)))
}
