use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::access::{self, UnitAccess};
use crate::approvals;
use crate::models::{Action, BusinessUnit, Metric, Module, PeriodActual, ScopeType, User, month_of};

#[derive(Serialize)]
pub struct OwnerDashboard {
    pub as_of: Date,
    pub pending_approvals: usize,
    pub units: Vec<UnitMonth>,
    /// Filled in once the Academy collections and ledger modules land; `null` until then.
    pub collections_today: Option<Decimal>,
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
    let as_of = laravel::now().in_tz("Asia/Colombo")?.date();
    let month = month_of(as_of);

    let units = match access::units_for(&user, Module::Reports, Action::View).await? {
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

    let units = units
        .iter()
        .map(|unit| UnitMonth {
            business_unit_id: unit.id,
            code: unit.code.clone(),
            name: unit.name.clone(),
            revenue: figure(unit.id, Metric::Revenue),
            expenses: figure(unit.id, Metric::Expenses),
            net_profit: figure(unit.id, Metric::NetProfitAccrual),
            collections: figure(unit.id, Metric::Collections),
        })
        .collect();

    Ok(Json(OwnerDashboard {
        as_of,
        pending_approvals: approvals::awaiting(&user).await?.len(),
        units,
        collections_today: None,
        bank_and_cash: None,
        outstanding: None,
    }))
}
