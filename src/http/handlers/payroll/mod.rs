//! Payroll REST API (spec section 4), mounted under `/api/payroll`.

pub mod apit_certificates;
pub mod apit_checks;
pub mod approval_chains;
pub mod attendance_builds;
pub mod attendance_confirmations;
pub mod attendance_days;
pub mod attendance_imports;
pub mod bank_file_templates;
pub mod bank_files;
pub mod device_id_links;
pub mod employees;
pub mod employments;
pub mod holidays;
pub mod leave_balances;
pub mod leave_entitlements;
pub mod leave_requests;
pub mod leave_types;
pub mod payroll_journals;
pub mod payroll_reports;
pub mod payroll_run_calculations;
pub mod payroll_run_inputs;
pub mod payroll_run_locks;
pub mod payroll_run_submissions;
pub mod payroll_runs;
pub mod payslip_deliveries;
pub mod payslip_pdfs;
pub mod payslips;
pub mod salary_components;
pub mod salary_revisions;
pub mod staff_loans;
pub mod statutory_rate_sets;
pub mod statutory_returns;
pub mod unmatched_device_ids;

use laravel::http::Download;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::access;
use crate::actions::payroll::reports::Report;
use crate::models::payroll::Employment;
use crate::models::{Action, Module, User};

/// For records that belong to a person rather than one unit (an employee, their leave and attendance): the user needs
/// the permission in at least one of the person's units, or company-wide.
pub async fn authorize_for_employee(
    user: &User,
    employee_id: u64,
    module: Module,
    action: Action,
) -> laravel::Result<()> {
    let units = Employment::query()
        .filter(Employment::employee_id.eq(employee_id))
        .pluck(Employment::business_unit_id)
        .await?;
    let access = access::units_for(user, module, action).await?;
    if units.iter().any(|unit| access.includes(*unit)) || access::allows(user, module, action, None).await? {
        return Ok(());
    }
    Err(laravel::abort(403))
}

/// For company-level views, settings and lists: the permission in any unit is enough. Returns the units the user may
/// act on, so lists can filter by them.
pub async fn authorize_any(user: &User, module: Module, action: Action) -> laravel::Result<access::UnitAccess> {
    let units = access::units_for(user, module, action).await?;
    if units.is_empty() {
        return Err(laravel::abort(403));
    }
    Ok(units)
}

/// Reads `2026-11` (or a full date) as the first day of that month.
pub fn parse_period(text: &str) -> laravel::Result<Date> {
    let date = text
        .parse::<Date>()
        .or_else(|_| format!("{text}-01").parse::<Date>())
        .map_err(|_| laravel::abort_with(422, format!("`{text}` is not a month like 2026-11.")))?;
    Ok(date.first_of_month())
}

#[laravel::query]
#[derive(Default)]
pub struct ReportQuery {
    pub period: Option<String>,
    pub year: Option<i16>,
    pub format: Option<String>,
}

impl ReportQuery {
    pub fn period(&self) -> laravel::Result<Date> {
        parse_period(
            self.period
                .as_deref()
                .ok_or_else(|| laravel::abort_with(422, "Give the month as period=2026-11."))?,
        )
    }

    pub fn wants_csv(&self) -> bool {
        self.format.as_deref() == Some("csv")
    }
}

/// A report as JSON, or as a CSV download with `?format=csv`.
pub fn respond(report: Report, query: &ReportQuery, file_name: &str) -> Response {
    if query.wants_csv() {
        return Download::new(format!("{file_name}.csv"), report.to_csv()).into_response();
    }
    Json(report).into_response()
}
