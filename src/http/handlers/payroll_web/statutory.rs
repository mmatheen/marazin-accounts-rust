use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;

use crate::http::handlers::payroll::apit_checks::{self as checks_api, CheckQuery};
use crate::http::handlers::payroll::statutory_rate_sets as rates_api;
use crate::models::User;

#[laravel::query]
#[derive(Default)]
pub struct CheckerInput {
    pub period: Option<String>,
    #[validate(min_value(0))]
    pub taxable_pay: Option<Decimal>,
    #[validate(min_value(0))]
    pub epf_base: Option<Decimal>,
}

/// The EPF, ETF and APIT rate sets, with the APIT checker: give a month and a monthly pay to see the deductions.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(input): Query<CheckerInput>,
) -> laravel::Result<Page> {
    let Json(rate_sets) = rates_api::index(Authenticated(user.clone())).await?;
    let check = match (&input.period, &input.taxable_pay) {
        (Some(period), Some(taxable_pay)) => {
            let query = CheckQuery {
                period: period.clone(),
                taxable_pay: taxable_pay.clone(),
                epf_base: input.epf_base.clone(),
            };
            Some(checks_api::show(Authenticated(user), Query(query)).await?.0)
        }
        _ => None,
    };
    Ok(inertia::render(
        "Payroll/Settings/Statutory",
        props! { rate_sets, check, input => serde_json::json!({
            "period": input.period,
            "taxable_pay": input.taxable_pay,
            "epf_base": input.epf_base,
        }) },
    ))
}
