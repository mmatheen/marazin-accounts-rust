use laravel::numeric::Decimal;
use laravel::prelude::*;

use super::{authorize_any, parse_period};
use crate::actions::payroll::apit_check::{self, Check};
use crate::models::{Action, Module, User};

#[laravel::query]
pub struct CheckQuery {
    /// The month, like `2026-11`.
    pub period: String,
    /// Monthly pay that APIT applies to.
    #[validate(min_value(0))]
    pub taxable_pay: Decimal,
    /// Monthly pay that EPF and ETF apply to; the taxable pay when left out.
    #[validate(min_value(0))]
    pub epf_base: Option<Decimal>,
}

/// APIT, EPF and ETF on one month's pay under the rates in force that month, band by band.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<CheckQuery>,
) -> laravel::Result<Json<Check>> {
    authorize_any(&user, Module::Payroll, Action::View).await?;
    let period = parse_period(&query.period)?;
    let epf_base = query.epf_base.unwrap_or_else(|| query.taxable_pay.clone());
    apit_check::check(period, &query.taxable_pay, &epf_base)
        .await?
        .map(Json)
        .ok_or_else(|| laravel::abort_with(422, "No statutory rates cover that month."))
}
