use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::http::handlers::financial_reports::{self, Statement, StatementOptions};
use crate::http::handlers::payroll_web::units;
use crate::models::{Account, User};

#[derive(Serialize)]
pub struct AccountOption {
    id: u64,
    code: String,
    name: String,
}

async fn accounts() -> laravel::Result<Vec<AccountOption>> {
    Ok(Account::query()
        .order_by(Account::code)
        .get()
        .await?
        .into_iter()
        .map(|account| AccountOption {
            id: account.id,
            code: account.code,
            name: account.name,
        })
        .collect())
}

pub async fn index(Authenticated(_user): Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Reports/Index",
        props! { units => units().await?, accounts => accounts().await? },
    ))
}

/// A financial statement shown on screen, with links to the same report as PDF and Excel.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(statement): Params<Statement>,
    Query(options): Query<StatementOptions>,
) -> laravel::Result<Page> {
    let (report, _) = financial_reports::build(&user, statement, &options).await?;
    Ok(inertia::render(
        "Reports/Show",
        props! { statement, report, units => units().await?, accounts => accounts().await? },
    ))
}
