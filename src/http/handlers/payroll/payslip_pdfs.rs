use laravel::http::Download;
use laravel::prelude::*;

use crate::access;
use crate::actions::payroll::outputs;
use crate::models::payroll::{Employee, PayrollRun, Payslip};
use crate::models::{Action, Module, User};

pub async fn show(Authenticated(user): Authenticated<User>, payslip: Payslip) -> laravel::Result<Download> {
    access::authorize(&user, Module::Payroll, Action::Print, Some(payslip.business_unit_id)).await?;
    let run = PayrollRun::find_or_fail(payslip.payroll_run_id).await?;
    outputs::ensure_locked(&run)?;
    let employee = Employee::find_or_fail(payslip.employee_id).await?;
    let pdf = outputs::payslip_pdf(&payslip).await?;
    Ok(Download::new(
        outputs::payslip_file_name(&payslip, &employee, &run),
        pdf,
    ))
}
