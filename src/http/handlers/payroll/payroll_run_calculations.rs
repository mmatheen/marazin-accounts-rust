use laravel::prelude::*;

use crate::access;
use crate::actions::payroll::runs;
use crate::models::payroll::PayrollRun;
use crate::models::{Action, Module, User};

/// Calculates (or recalculates) a draft run with the payroll engine.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut payroll_run: PayrollRun,
) -> laravel::Result<Json<PayrollRun>> {
    access::authorize(&user, Module::Payroll, Action::Edit, Some(payroll_run.business_unit_id)).await?;
    runs::calculate(&mut payroll_run, &user).await?;
    payroll_run.refresh().await?;
    Ok(Json(payroll_run))
}
