use laravel::http::{Created, NoContent};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;

use super::parse_period;
use crate::access;
use crate::audit::{self, Entry};
use crate::models::payroll::{Employee, PayrollRun, Payslip, RunKind, RunStatus};
use crate::models::{Action, BusinessUnit, Module, User};

#[laravel::query]
#[derive(Default)]
pub struct RunFilters {
    pub unit: Option<u64>,
    pub period: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewRun {
    #[validate(required, exists(BusinessUnit::id))]
    pub business_unit_id: u64,
    /// The month paid, as `2026-11`.
    #[validate(required)]
    pub period: String,
    pub kind: Option<RunKind>,
    /// The leaver, for a final settlement run.
    #[validate(exists(Employee::id))]
    pub employee_id: Option<u64>,
    #[validate(exists(PayrollRun::id))]
    pub corrects_run_id: Option<u64>,
    /// GUESS(input 12): the attendance window defaults to the calendar month until the cut-off date is known.
    pub attendance_from: Option<Date>,
    pub attendance_to: Option<Date>,
    /// Defaults to the month's last day.
    pub pay_date: Option<Date>,
    #[validate(max_length(2000))]
    pub notes: Option<String>,
}

#[derive(Serialize)]
pub struct RunDetail {
    #[serde(flatten)]
    pub run: PayrollRun,
    pub payslips: Vec<Payslip>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<RunFilters>,
) -> laravel::Result<Json<Vec<PayrollRun>>> {
    let units = super::authorize_any(&user, Module::Payroll, Action::View).await?;
    let mut query = PayrollRun::query()
        .order_by(PayrollRun::period.desc())
        .order_by(PayrollRun::id.desc());
    if let Some(unit) = filters.unit {
        query = query.filter(PayrollRun::business_unit_id.eq(unit));
    }
    if let Some(period) = filters.period.as_deref() {
        query = query.filter(PayrollRun::period.eq(parse_period(period)?));
    }
    Ok(Json(
        query
            .get()
            .await?
            .into_iter()
            .filter(|r| units.includes(r.business_unit_id))
            .collect(),
    ))
}

/// Opens a run for one unit and month: one regular run per unit per month, plus off-cycle runs for final
/// settlements, bonuses, arrears and corrections to a locked run (spec 4.5).
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewRun>,
) -> laravel::Result<Created<PayrollRun>> {
    access::authorize(&user, Module::Payroll, Action::Create, Some(input.business_unit_id)).await?;

    let period = parse_period(&input.period)?;
    let kind = input.kind.unwrap_or(RunKind::Regular);
    let attendance_from = input.attendance_from.unwrap_or(period);
    let attendance_to = input.attendance_to.unwrap_or(period.last_of_month());
    if attendance_to < attendance_from {
        invalid!(attendance_to => "The attendance window ends before it starts.");
    }
    if kind == RunKind::FinalSettlement && input.employee_id.is_none() {
        invalid!(employee_id => "A final settlement run is for one employee.");
    }
    if kind == RunKind::Correction && input.corrects_run_id.is_none() {
        invalid!(corrects_run_id => "Name the locked run this corrects.");
    }
    if let Some(original) = input.corrects_run_id {
        let original = PayrollRun::find_or_fail(original).await?;
        if original.status != RunStatus::Locked
            || original.business_unit_id != input.business_unit_id
            || original.period != period
        {
            invalid!(corrects_run_id => "A correction applies to a locked run of the same unit and month.");
        }
    }
    if kind == RunKind::Regular {
        let exists = PayrollRun::query()
            .filter(PayrollRun::business_unit_id.eq(input.business_unit_id))
            .filter(PayrollRun::period.eq(period))
            .filter(PayrollRun::kind.eq(RunKind::Regular))
            .exists()
            .await?;
        if exists {
            invalid!(period => "This unit already has a regular run for that month. Use a correction run to change a locked one.");
        }
    }

    let run = laravel::db::transaction(async |_| {
        let run = create!(PayrollRun {
            business_unit_id: input.business_unit_id,
            period,
            kind,
            employee_id: input.employee_id,
            corrects_run_id: input.corrects_run_id,
            attendance_from,
            attendance_to,
            pay_date: input.pay_date.unwrap_or(period.last_of_month()),
            notes: input.notes.clone(),
            created_by: user.id,
        })
        .await?;
        audit::record(
            Some(&user),
            Entry::new("payroll_run.created", "payroll_run", run.id)
                .unit(run.business_unit_id)
                .after(&run),
        )
        .await?;
        Ok(run)
    })
    .await?;

    Ok(Created(run))
}

/// The run with every payslip, including each payslip's change against last month and its warnings.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    payroll_run: PayrollRun,
) -> laravel::Result<Json<RunDetail>> {
    access::authorize(&user, Module::Payroll, Action::View, Some(payroll_run.business_unit_id)).await?;
    let payslips = Payslip::query()
        .filter(Payslip::payroll_run_id.eq(payroll_run.id))
        .with(Payslip::employee)
        .order_by(Payslip::id.asc())
        .get()
        .await?;
    Ok(Json(RunDetail {
        run: payroll_run,
        payslips,
    }))
}

/// Discards a run that hasn't gone for approval yet.
pub async fn destroy(Authenticated(user): Authenticated<User>, payroll_run: PayrollRun) -> laravel::Result<NoContent> {
    access::authorize(
        &user,
        Module::Payroll,
        Action::Delete,
        Some(payroll_run.business_unit_id),
    )
    .await?;
    if !payroll_run.is_editable() {
        return Err(laravel::abort_with(409, "Only a draft or rejected run can be deleted."));
    }
    audit::record(
        Some(&user),
        Entry::new("payroll_run.deleted", "payroll_run", payroll_run.id)
            .unit(payroll_run.business_unit_id)
            .before(&payroll_run),
    )
    .await?;
    payroll_run.delete().await?;
    Ok(NoContent)
}
