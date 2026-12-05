use laravel::http::Download;
use laravel::prelude::*;

use super::ReportQuery;
use crate::access;
use crate::actions::payroll::outputs;
use crate::models::payroll::PayrollRun;
use crate::models::{Action, Module, User};

/// The locked run's payroll journal for its unit, as JSON lines or, with `?format=csv`, a file for Zoho Books.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    payroll_run: PayrollRun,
    Query(query): Query<ReportQuery>,
) -> laravel::Result<Response> {
    access::authorize(
        &user,
        Module::Payroll,
        Action::Export,
        Some(payroll_run.business_unit_id),
    )
    .await?;
    outputs::ensure_locked(&payroll_run)?;

    let lines = outputs::journal(&payroll_run).await?;
    if query.wants_csv() {
        let name = format!("payroll-journal-{}.csv", payroll_run.reference());
        return Ok(Download::new(name, outputs::journal_csv(&payroll_run, &lines)).into_response());
    }
    Ok(Json(lines).into_response())
}
