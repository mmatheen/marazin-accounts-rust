use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::http::handlers::trial_balances::ReportFilters;
use crate::models::{Account, Basis, User};
use crate::reports::financial;
use crate::support::reports::{Format, Report};

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Statement {
    ProfitAndLoss,
    BalanceSheet,
    CashFlow,
    TrialBalance,
    GeneralLedger,
    DayBook,
}

#[laravel::query]
pub struct StatementOptions {
    pub business_unit_id: Option<u64>,
    pub from: Option<Date>,
    pub to: Option<Date>,
    pub basis: Option<Basis>,
    pub location_id: Option<u64>,
    pub cost_centre_id: Option<u64>,
    /// Required for the general ledger.
    pub account_id: Option<u64>,
    #[default]
    pub format: Format,
}

/// `GET /api/financial-reports/{statement}`: per unit, or consolidated without a unit.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(statement): Params<Statement>,
    Query(options): Query<StatementOptions>,
) -> laravel::Result<Response> {
    let (report, name) = build(&user, statement, &options).await?;
    report.respond(&name, options.format)
}

/// The report and a file name for it, once the user is allowed to see that scope.
pub async fn build(user: &User, statement: Statement, options: &StatementOptions) -> laravel::Result<(Report, String)> {
    let filter = ReportFilters {
        business_unit_id: options.business_unit_id,
        from: options.from,
        to: options.to,
        basis: options.basis,
        location_id: options.location_id,
        cost_centre_id: options.cost_centre_id,
    }
    .authorized_for(user)
    .await?;

    let report = match statement {
        Statement::ProfitAndLoss => financial::profit_and_loss(&filter).await?,
        Statement::BalanceSheet => financial::balance_sheet(&filter).await?,
        Statement::CashFlow => financial::cash_flow(&filter).await?,
        Statement::TrialBalance => financial::trial_balance(&filter).await?,
        Statement::DayBook => financial::day_book(&filter).await?,
        Statement::GeneralLedger => {
            let Some(account_id) = options.account_id else {
                laravel::validation::invalid!(account_id => "Choose the account for the general ledger.");
            };
            financial::general_ledger(&Account::find_or_fail(account_id).await?, &filter).await?
        }
    };

    let scope = options
        .business_unit_id
        .map_or("consolidated".to_string(), |unit| format!("unit-{unit}"));
    let name = format!(
        "{}-{scope}-{}",
        report.title.to_lowercase().replace([' ', ':'], "-"),
        filter.to
    );

    Ok((report, name))
}
