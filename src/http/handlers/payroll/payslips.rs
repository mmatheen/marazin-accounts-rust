use laravel::prelude::*;

use crate::access;
use crate::models::payroll::Payslip;
use crate::models::{Action, Module, User};

pub async fn show(Authenticated(user): Authenticated<User>, payslip: Payslip) -> laravel::Result<Json<Payslip>> {
    access::authorize(&user, Module::Payroll, Action::View, Some(payslip.business_unit_id)).await?;
    Ok(Json(
        Payslip::query()
            .with((Payslip::employee, Payslip::employment))
            .find_or_fail(payslip.id)
            .await?,
    ))
}
