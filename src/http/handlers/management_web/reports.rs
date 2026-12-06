use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::http::handlers::budgets as budgets_api;
use crate::http::handlers::financial_reports::{self, Statement, StatementOptions};
use crate::http::handlers::payroll_web::units;
use crate::http::handlers::{payables_aging, receivables_aging};
use crate::models::{Account, Budget, User};
use crate::reports::aging;
use crate::support::reports::Report;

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

/// The tabs of the Financial reports screen (docs/UI-REFERENCE.md). The statements come from the ledger, the aging
/// tabs from open invoices and bills, and budget vs actual from budgets and monthly figures.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tab {
    ProfitAndLoss,
    BalanceSheet,
    TrialBalance,
    CashFlow,
    ReceivablesAging,
    PayablesAging,
    DayBook,
    BudgetVsActual,
    GeneralLedger,
}

impl Tab {
    fn statement(self) -> Option<Statement> {
        match self {
            Tab::ProfitAndLoss => Some(Statement::ProfitAndLoss),
            Tab::BalanceSheet => Some(Statement::BalanceSheet),
            Tab::TrialBalance => Some(Statement::TrialBalance),
            Tab::CashFlow => Some(Statement::CashFlow),
            Tab::DayBook => Some(Statement::DayBook),
            Tab::GeneralLedger => Some(Statement::GeneralLedger),
            Tab::ReceivablesAging | Tab::PayablesAging | Tab::BudgetVsActual => None,
        }
    }
}

#[laravel::query]
pub struct BudgetChoice {
    pub budget_id: Option<u64>,
}

pub async fn index() -> Redirect {
    Redirect::to("/accounting/reports/profit-and-loss")
}

/// One tab of the Financial reports screen. Statements and aging show on screen with links to the same report as
/// PDF and Excel; a general ledger needs an account, which the screen asks for.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(tab): Params<Tab>,
    Query(options): Query<StatementOptions>,
    Query(choice): Query<BudgetChoice>,
) -> laravel::Result<Page> {
    let report = match tab {
        Tab::GeneralLedger if options.account_id.is_none() => None,
        Tab::BudgetVsActual => None,
        _ => Some(build(&user, tab, &options).await?.0),
    };

    let (budgets, budget) = match tab {
        Tab::BudgetVsActual => {
            let Json(budgets) = budgets_api::index(Authenticated(user.clone())).await?;
            let chosen = choice.budget_id.or(budgets.first().map(|budget| budget.id));
            let budget = match chosen {
                Some(id) => {
                    let Json(detail) =
                        budgets_api::show(Authenticated(user.clone()), Budget::find_or_fail(id).await?).await?;
                    Some(detail)
                }
                None => None,
            };
            (budgets, budget)
        }
        _ => (Vec::new(), None),
    };

    Ok(inertia::render(
        "Reports/Show",
        props! {
            tab,
            report,
            budgets,
            budget,
            units => units().await?,
            accounts => accounts().await?,
        },
    ))
}

/// The tab as a PDF, Excel file or JSON (`format`).
pub async fn export(
    Authenticated(user): Authenticated<User>,
    Params(tab): Params<Tab>,
    Query(options): Query<StatementOptions>,
) -> laravel::Result<Response> {
    let (report, name) = build(&user, tab, &options).await?;
    report.respond(&name, options.format)
}

async fn build(user: &User, tab: Tab, options: &StatementOptions) -> laravel::Result<(Report, String)> {
    if let Some(statement) = tab.statement() {
        return financial_reports::build(user, statement, options).await;
    }

    let report = match tab {
        Tab::ReceivablesAging => {
            let filters = receivables_aging::AgingFilters {
                business_unit_id: options.business_unit_id,
                as_of: options.to,
            };
            let Json(aging) = receivables_aging::show(Authenticated(user.clone()), Query(filters)).await?;
            aging::build("Receivables aging", "Client", &aging, options.business_unit_id).await?
        }
        Tab::PayablesAging => {
            let filters = payables_aging::AgingFilters {
                business_unit_id: options.business_unit_id,
                as_of: options.to,
            };
            let Json(aging) = payables_aging::show(Authenticated(user.clone()), Query(filters)).await?;
            aging::build("Payables aging", "Vendor", &aging, options.business_unit_id).await?
        }
        _ => return Err(laravel::abort(404)),
    };

    let as_of: Date = options.to.unwrap_or(laravel::now().in_tz("Asia/Colombo")?.date());
    let scope = options
        .business_unit_id
        .map_or("all-units".to_string(), |unit| format!("unit-{unit}"));
    let name = format!("{}-{scope}-{as_of}", report.title.to_lowercase().replace(' ', "-"));
    Ok((report, name))
}
