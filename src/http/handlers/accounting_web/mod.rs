//! Screens for billing, purchases, banking and the general ledger (spec section 6). Each handler renders an
//! Inertia page or handles a form by calling the matching JSON handler, so permissions, validation and audit
//! stay in one place; these only gather props, flash a message and redirect.

pub mod accounting;
pub mod banking;
pub mod purchases;
pub mod sales;

use serde::Serialize;

use crate::access;
use crate::http::handlers::selected_unit;
use crate::models::{Account, AccountType, Action, BusinessUnit, CostCentre, Location, Module, User};

#[derive(Serialize)]
pub struct Unit {
    pub id: u64,
    pub code: String,
    pub name: String,
}

pub async fn units() -> laravel::Result<Vec<Unit>> {
    Ok(BusinessUnit::query()
        .order_by(BusinessUnit::id)
        .get()
        .await?
        .into_iter()
        .map(|unit| Unit {
            id: unit.id,
            code: unit.code,
            name: unit.name,
        })
        .collect())
}

#[derive(Serialize)]
pub struct Place {
    pub id: u64,
    pub name: String,
    pub business_unit_id: Option<u64>,
}

pub async fn locations() -> laravel::Result<Vec<Place>> {
    Ok(Location::query()
        .order_by(Location::name)
        .get()
        .await?
        .into_iter()
        .map(|location| Place {
            id: location.id,
            name: location.name,
            business_unit_id: location.business_unit_id,
        })
        .collect())
}

/// What a select box needs to offer an account from the chart.
#[derive(Serialize)]
pub struct AccountOption {
    pub id: u64,
    pub code: String,
    pub name: String,
    pub account_type: AccountType,
    pub business_unit_id: Option<u64>,
}

pub async fn accounts() -> laravel::Result<Vec<AccountOption>> {
    Ok(Account::query()
        .filter(Account::is_active.eq(true))
        .order_by(Account::code)
        .get()
        .await?
        .into_iter()
        .map(|account| AccountOption {
            id: account.id,
            code: account.code,
            name: account.name,
            account_type: account.account_type,
            business_unit_id: account.business_unit_id,
        })
        .collect())
}

#[derive(Serialize)]
pub struct CostCentreOption {
    pub id: u64,
    pub name: String,
    pub business_unit_id: u64,
}

pub async fn cost_centres() -> laravel::Result<Vec<CostCentreOption>> {
    Ok(CostCentre::query()
        .filter(CostCentre::is_active.eq(true))
        .order_by(CostCentre::name)
        .get()
        .await?
        .into_iter()
        .map(|centre| CostCentreOption {
            id: centre.id,
            name: centre.name,
            business_unit_id: centre.business_unit_id,
        })
        .collect())
}

/// Which actions the signed-in user may take in a module, so pages can hide what would be refused.
#[derive(Serialize)]
pub struct Abilities {
    pub create: bool,
    pub approve: bool,
}

pub async fn abilities(user: &User, module: Module) -> laravel::Result<Abilities> {
    Ok(Abilities {
        create: !access::units_for(user, module, Action::Create).await?.is_empty(),
        approve: !access::units_for(user, module, Action::Approve).await?.is_empty(),
    })
}

pub fn colombo_today() -> laravel::Result<laravel::time::civil::Date> {
    Ok(laravel::now().in_tz("Asia/Colombo")?.date())
}

/// Where money can be received into or paid from: each active bank account, petty cash box and card,
/// offered by its ledger account id (what the billing and purchases forms take).
#[derive(Serialize)]
pub struct MoneyOption {
    pub id: u64,
    pub account_id: u64,
    pub name: String,
    pub kind: crate::models::MoneyAccountKind,
    pub business_unit_id: u64,
}

pub async fn money_options() -> laravel::Result<Vec<MoneyOption>> {
    Ok(crate::models::MoneyAccount::query()
        .filter(crate::models::MoneyAccount::is_active.eq(true))
        .order_by(crate::models::MoneyAccount::name)
        .get()
        .await?
        .into_iter()
        .map(|money| MoneyOption {
            id: money.id,
            account_id: money.account_id,
            name: money.name,
            kind: money.kind,
            business_unit_id: money.business_unit_id,
        })
        .collect())
}

/// A list filter's unit, falling back to the unit picked in the sidebar switcher.
pub fn scoped(session: &laravel::prelude::Session, unit: Option<u64>) -> Option<u64> {
    unit.or_else(|| selected_unit::current(session))
}
