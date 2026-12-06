use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::access::{self, UnitAccess};
use crate::actions::ledger::{self, AccountBalance, BalanceFilter};
use crate::approvals;
use crate::models::{AccountType, Action, BusinessUnit, Metric, Module, PeriodActual, ScopeType, User, month_of};

#[derive(Serialize)]
pub struct OwnerDashboard {
    pub as_of: Date,
    pub pending_approvals: usize,
    pub units: Vec<UnitMonth>,
    /// Filled in once Academy collections feed the dashboard; `null` until then.
    pub collections_today: Option<Decimal>,
    /// From the ledger: cash and bank accounts, and receivables, across the units shown.
    pub bank_and_cash: Option<Decimal>,
    pub outstanding: Option<Decimal>,
}

#[derive(Serialize)]
pub struct UnitMonth {
    pub business_unit_id: u64,
    pub code: String,
    pub name: String,
    pub revenue: Option<Decimal>,
    pub expenses: Option<Decimal>,
    pub net_profit: Option<Decimal>,
    pub collections: Option<Decimal>,
}

/// The mobile app's home screen (spec 7.5): month to date, per unit the user can see.
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<OwnerDashboard>> {
    Ok(Json(for_user(&user).await?))
}

/// Month-to-date figures come from entered period actuals where they exist, otherwise from the ledger.
pub async fn for_user(user: &User) -> laravel::Result<OwnerDashboard> {
    let as_of = laravel::now().in_tz("Asia/Colombo")?.date();
    let month = month_of(as_of);

    let units = match access::units_for(user, Module::Reports, Action::View).await? {
        UnitAccess::All => BusinessUnit::query().order_by(BusinessUnit::code).get().await?,
        UnitAccess::Only(ids) => {
            BusinessUnit::query()
                .filter(BusinessUnit::id.is_in(ids))
                .order_by(BusinessUnit::code)
                .get()
                .await?
        }
    };

    let actuals = PeriodActual::query()
        .filter(PeriodActual::scope_type.eq(ScopeType::Unit) & PeriodActual::period.eq(month))
        .filter(PeriodActual::scope_id.is_in(units.iter().map(|unit| unit.id).collect::<Vec<_>>()))
        .get()
        .await?;
    let figure = |unit: u64, metric: Metric| {
        actuals
            .iter()
            .find(|actual| actual.scope_id == unit && actual.metric == metric)
            .map(|actual| actual.amount.clone())
    };

    let mut rows = Vec::new();
    let mut bank_and_cash = 0;
    let mut outstanding = 0;
    for unit in &units {
        let month_balances = ledger::trial_balance(&BalanceFilter {
            business_unit_id: Some(unit.id),
            from: Some(month),
            ..BalanceFilter::as_of(as_of)
        })
        .await?;
        let to_date = ledger::trial_balance(&BalanceFilter {
            business_unit_id: Some(unit.id),
            ..BalanceFilter::as_of(as_of)
        })
        .await?;
        let total = |rows: &[AccountBalance], keep: fn(&AccountBalance) -> bool| -> i64 {
            rows.iter()
                .filter(|row| keep(row))
                .map(AccountBalance::balance_cents)
                .sum()
        };
        let income = total(&month_balances, |row| row.account_type == AccountType::Income);
        let expenses = total(&month_balances, |row| row.account_type == AccountType::Expense);
        bank_and_cash += total(&to_date, |row| row.code.starts_with("11") || row.code.starts_with("12"));
        outstanding += total(&to_date, |row| row.code.starts_with("13"));

        rows.push(UnitMonth {
            business_unit_id: unit.id,
            code: unit.code.clone(),
            name: unit.name.clone(),
            revenue: figure(unit.id, Metric::Revenue).or(Some(cents(income))),
            expenses: figure(unit.id, Metric::Expenses).or(Some(cents(expenses))),
            net_profit: figure(unit.id, Metric::NetProfitAccrual).or(Some(cents(income - expenses))),
            collections: figure(unit.id, Metric::Collections),
        });
    }

    Ok(OwnerDashboard {
        as_of,
        pending_approvals: approvals::awaiting(user).await?.len(),
        units: rows,
        collections_today: None,
        bank_and_cash: Some(cents(bank_and_cash)),
        outstanding: Some(cents(outstanding)),
    })
}

fn cents(value: i64) -> Decimal {
    (Decimal::from(value) / Decimal::from(100)).with_scale(2)
}
