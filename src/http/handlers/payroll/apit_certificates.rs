use laravel::prelude::*;

use super::{ReportQuery, authorize_for_employee, respond};
use crate::actions::payroll::reports;
use crate::models::payroll::Employee;
use crate::models::{Action, Module, User};

/// The employee's annual APIT certificate for a year of assessment, `?year=2026` meaning April 2026 to March 2027.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    employee: Employee,
    Query(query): Query<ReportQuery>,
) -> laravel::Result<Response> {
    authorize_for_employee(&user, employee.id, Module::Payroll, Action::Export).await?;
    let year = query
        .year
        .ok_or_else(|| laravel::abort_with(422, "Give the year of assessment as year=2026."))?;
    let report = reports::apit_certificate(&employee, year).await?;
    Ok(respond(
        report,
        &query,
        &format!("apit-certificate-{}-{year}", employee.employee_no),
    ))
}
