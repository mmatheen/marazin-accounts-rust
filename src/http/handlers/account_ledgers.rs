use laravel::prelude::*;
use serde::Serialize;

use super::trial_balances::ReportFilters;
use crate::actions::ledger::{self, LedgerLine};
use crate::models::{Account, User};

#[derive(Serialize)]
pub struct AccountLedger {
    account: Account,
    opening_balance_cents: i64,
    lines: Vec<LedgerLine>,
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    account: Account,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Json<AccountLedger>> {
    let filter = filters.authorized_for(&user).await?;
    let (opening_balance_cents, lines) = ledger::account_lines(account.id, &filter).await?;

    Ok(Json(AccountLedger {
        account,
        opening_balance_cents,
        lines,
    }))
}
