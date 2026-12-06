use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::access;
use crate::actions::aging::{self, Aging};
use crate::models::{Action, Module, User};

#[laravel::query]
#[derive(Default)]
pub struct AgingFilters {
    pub business_unit_id: Option<u64>,
    pub as_of: Option<Date>,
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<AgingFilters>,
) -> laravel::Result<Json<Aging>> {
    let units = access::units_for(&user, Module::Billing, Action::View).await?;
    laravel::abort_if(units.is_empty(), 403)?;
    if let Some(unit) = filters.business_unit_id {
        laravel::abort_unless(units.includes(unit), 403)?;
    }

    let as_of = match filters.as_of {
        Some(date) => date,
        None => laravel::now().in_tz("Asia/Colombo")?.date(),
    };

    Ok(Json(aging::receivables(units, filters.business_unit_id, as_of).await?))
}
