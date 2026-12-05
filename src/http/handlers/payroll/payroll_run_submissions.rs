use laravel::prelude::*;

use crate::access;
use crate::actions::payroll::runs;
use crate::models::payroll::PayrollRun;
use crate::models::{Action, Module, User};

/// Sends a calculated run for multi-level approval.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut payroll_run: PayrollRun,
) -> laravel::Result<Json<PayrollRun>> {
    access::authorize(&user, Module::Payroll, Action::Edit, Some(payroll_run.business_unit_id)).await?;
    runs::submit(&mut payroll_run, &user).await?;
    payroll_run.refresh().await?;
    Ok(Json(payroll_run))
}
