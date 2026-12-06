use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::access;
use crate::actions::ledger::{self, AccountBalance, BalanceFilter};
use crate::models::{Action, Basis, Module, User};

/// Report filters shared by the ledger's reports. Leaving out the unit gives the consolidated view.
#[laravel::query]
#[derive(Default)]
pub struct ReportFilters {
    pub business_unit_id: Option<u64>,
    pub from: Option<Date>,
    pub to: Option<Date>,
    pub basis: Option<Basis>,
    pub location_id: Option<u64>,
    pub cost_centre_id: Option<u64>,
}

impl ReportFilters {
    pub async fn authorized_for(self, user: &User) -> laravel::Result<BalanceFilter> {
        access::authorize(user, Module::Ledger, Action::View, self.business_unit_id).await?;

        let to = match self.to {
            Some(to) => to,
            None => laravel::now().in_tz("Asia/Colombo")?.date(),
        };

        Ok(BalanceFilter {
            business_unit_id: self.business_unit_id,
            from: self.from,
            to,
            basis: self.basis.unwrap_or(Basis::Accrual),
            location_id: self.location_id,
            cost_centre_id: self.cost_centre_id,
        })
    }
}

#[derive(Serialize)]
pub struct TrialBalance {
    accounts: Vec<AccountBalance>,
    debit_cents: i64,
    credit_cents: i64,
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Json<TrialBalance>> {
    let filter = filters.authorized_for(&user).await?;
    let accounts = ledger::trial_balance(&filter).await?;

    Ok(Json(TrialBalance {
        debit_cents: accounts.iter().map(|row| row.debit_cents).sum(),
        credit_cents: accounts.iter().map(|row| row.credit_cents).sum(),
        accounts,
    }))
}
