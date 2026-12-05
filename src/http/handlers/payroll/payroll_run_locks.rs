use laravel::prelude::*;

use crate::access;
use crate::actions::payroll::runs;
use crate::models::payroll::PayrollRun;
use crate::models::{Action, Module, User};

/// Locks an approved run and books its loan and advance recoveries.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut payroll_run: PayrollRun,
) -> laravel::Result<Json<PayrollRun>> {
    access::authorize(
        &user,
        Module::Payroll,
        Action::Approve,
        Some(payroll_run.business_unit_id),
    )
    .await?;
    runs::lock(&mut payroll_run, &user).await?;
    payroll_run.refresh().await?;
    Ok(Json(payroll_run))
}
