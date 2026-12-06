use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use super::units;
use crate::config::payroll::Payroll;
use crate::http::handlers::payroll::employees::{self as employees_api, EditEmployee, EmployeeFilters};
use crate::http::handlers::payroll::employments::{self as employments_api, EditEmployment};
use crate::models::User;
use crate::models::payroll::{Employee, Employment};

/// Company-wide payroll settings that live in `.env`, shown so staff know what is in force.
#[derive(Serialize)]
struct Policy {
    multi_unit_policy: String,
    variance_threshold: u32,
    loan_max_basic_multiple: u32,
    loan_max_instalments: u32,
    gratuity_min_years: u32,
}

/// Each person's shift and each employment's late, overtime and no-pay rules (spec 4.3), plus the company settings.
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let Json(employees) = employees_api::index(Authenticated(user.clone()), Query(EmployeeFilters::default())).await?;
    let ids: Vec<u64> = employees.iter().map(|e| e.id).collect();
    let employments = Employment::query()
        .filter(Employment::employee_id.is_in(ids))
        .filter(Employment::ends_on.is_null())
        .order_by(Employment::id.asc())
        .get()
        .await?;
    let config = Payroll::current();
    let policy = Policy {
        multi_unit_policy: config.multi_unit_policy,
        variance_threshold: config.variance_threshold,
        loan_max_basic_multiple: config.loan_max_basic_multiple,
        loan_max_instalments: config.loan_max_instalments,
        gratuity_min_years: config.gratuity_min_years,
    };
    Ok(inertia::render(
        "Payroll/Settings/PayRules",
        props! { employees, employments, units => units().await?, policy },
    ))
}

pub async fn update_shift(
    user: Authenticated<User>,
    employee: Employee,
    input: Valid<EditEmployee>,
) -> laravel::Result<Redirect> {
    let _ = employees_api::update(user, employee, input).await?;
    inertia::flash(
        "toast",
        "Shift saved. Rebuild attendance to apply it to days already imported.",
    )?;
    Ok(Redirect::back())
}

pub async fn update_rules(
    user: Authenticated<User>,
    employment: Employment,
    input: Valid<EditEmployment>,
) -> laravel::Result<Redirect> {
    let _ = employments_api::update(user, employment, input).await?;
    inertia::flash("toast", "Pay rules saved. They apply from the next calculation.")?;
    Ok(Redirect::back())
}
