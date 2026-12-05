use laravel::http::Created;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;

use super::authorize_any;
use crate::models::payroll::LeaveType;
use crate::models::{Action, Module, User};

#[laravel::input(fills = LeaveType)]
#[validate(authenticated)]
pub struct NewLeaveType {
    #[transform(uppercase)]
    #[validate(required, max_length(32), alpha_dash, unique(LeaveType::code))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    #[serde(default = "paid")]
    pub is_paid: bool,
    #[validate(min_value(0), max_value(366))]
    pub default_days: Decimal,
}

fn paid() -> bool {
    true
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<LeaveType>>> {
    authorize_any(&user, Module::Employees, Action::View).await?;
    Ok(Json(LeaveType::query().order_by(LeaveType::id.asc()).get().await?))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewLeaveType>,
) -> laravel::Result<Created<LeaveType>> {
    authorize_any(&user, Module::Settings, Action::Edit).await?;
    Ok(Created(create!(LeaveType { ..input }).await?))
}
