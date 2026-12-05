use laravel::prelude::*;

use super::authorize_for_employee;
use crate::actions::payroll::leave::{self, Balance};
use crate::models::payroll::Employee;
use crate::models::{Action, Module, User};

#[laravel::query]
#[derive(Default)]
pub struct BalanceQuery {
    pub year: Option<i16>,
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    employee: Employee,
    Query(query): Query<BalanceQuery>,
) -> laravel::Result<Json<Vec<Balance>>> {
    authorize_for_employee(&user, employee.id, Module::Employees, Action::View).await?;
    let year = query.year.unwrap_or_else(|| laravel::now().date().year());
    Ok(Json(leave::balances(&employee, year).await?))
}
