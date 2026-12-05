use laravel::prelude::*;

use super::{ReportQuery, authorize_any, respond};
use crate::access;
use crate::actions::payroll::reports;
use crate::models::payroll::{Employee, PayrollRun};
use crate::models::{Action, Module, User};

#[laravel::query]
#[derive(Default)]
pub struct Subject {
    pub run: Option<u64>,
    pub employee: Option<u64>,
}

/// Payroll reports (spec 4.6): `register` (`run=`), `cost` and `statutory` (`period=`), `loans`, `leave` (`year=`)
/// and `ytd` (`employee=`, `period=`). Add `format=csv` to download.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(name): Params<String>,
    Query(subject): Query<Subject>,
    Query(query): Query<ReportQuery>,
) -> laravel::Result<Response> {
    let report = match name.as_str() {
        "register" => {
            let run = PayrollRun::find_or_fail(
                subject
                    .run
                    .ok_or_else(|| laravel::abort_with(422, "Name the run as run=ID."))?,
            )
            .await?;
            access::authorize(&user, Module::Payroll, Action::View, Some(run.business_unit_id)).await?;
            reports::register(&run).await?
        }
        "cost" => {
            authorize_any(&user, Module::Reports, Action::View).await?;
            reports::cost_by_department(query.period()?).await?
        }
        "statutory" => {
            authorize_any(&user, Module::Payroll, Action::View).await?;
            reports::statutory_summary(query.period()?).await?
        }
        "loans" => {
            authorize_any(&user, Module::Payroll, Action::View).await?;
            reports::loan_balances().await?
        }
        "leave" => {
            authorize_any(&user, Module::Employees, Action::View).await?;
            reports::leave_balances(query.year.unwrap_or_else(|| laravel::now().date().year())).await?
        }
        "ytd" => {
            let employee = Employee::find_or_fail(
                subject
                    .employee
                    .ok_or_else(|| laravel::abort_with(422, "Name the employee as employee=ID."))?,
            )
            .await?;
            super::authorize_for_employee(&user, employee.id, Module::Payroll, Action::View).await?;
            let period = query
                .period
                .as_deref()
                .map(super::parse_period)
                .transpose()?
                .unwrap_or_else(|| laravel::now().date());
            reports::year_to_date(&employee, period).await?
        }
        _ => return Err(laravel::abort(404)),
    };
    Ok(respond(report, &query, &format!("payroll-{name}")))
}
