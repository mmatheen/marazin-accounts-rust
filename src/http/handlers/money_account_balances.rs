use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::access;
use crate::actions::banking::{self, ReconciliationSummary};
use crate::models::{Action, Module, MoneyAccount, User};

#[laravel::query]
pub struct BalanceQuery {
    as_of: Option<Date>,
    /// When given, the answer also says whether the books agree with this statement balance.
    statement_balance_cents: Option<i64>,
}

#[derive(Serialize)]
pub struct Balance {
    as_of: Date,
    balance_cents: i64,
    reconciliation: Option<ReconciliationSummary>,
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    money_account: MoneyAccount,
    Query(query): Query<BalanceQuery>,
) -> laravel::Result<Json<Balance>> {
    access::authorize(
        &user,
        Module::Banking,
        Action::View,
        Some(money_account.business_unit_id),
    )
    .await?;

    let as_of = match query.as_of {
        Some(day) => day,
        None => laravel::now().in_tz("Asia/Colombo")?.date(),
    };
    let reconciliation = match query.statement_balance_cents {
        Some(statement) => Some(banking::summarise(&money_account, as_of, statement).await?),
        None => None,
    };

    Ok(Json(Balance {
        as_of,
        balance_cents: banking::book_balance(&money_account, as_of).await?,
        reconciliation,
    }))
}
