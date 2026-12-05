use laravel::prelude::*;
use laravel::time::civil::Date;
use serde_json::json;

use super::authorize_any;
use crate::actions::payroll::attendance;
use crate::models::payroll::Employee;
use crate::models::{Action, Module, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewBuild {
    #[validate(required)]
    pub from: Date,
    #[validate(required, after_or_equal(from))]
    pub to: Date,
    #[validate(exists(Employee::id))]
    pub employee_id: Option<u64>,
}

/// Works out attendance days again for a date range, for example after adding a holiday or before a cut-off so days
/// with no punch show up as absences to review. Only employees mapped to the machine are built.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewBuild>,
) -> laravel::Result<Json<serde_json::Value>> {
    authorize_any(&user, Module::Attendance, Action::Create).await?;
    if input.to.since(input.from)?.get_days() > 62 {
        laravel::validation::invalid!(to => "Build at most two months at a time.");
    }

    let mut query = Employee::query().filter(Employee::attendance_device_user_id.is_not_null());
    if let Some(id) = input.employee_id {
        query = query.filter(Employee::id.eq(id));
    }
    let employees = query.get().await?;
    for employee in &employees {
        attendance::rebuild(employee, input.from, input.to).await?;
    }

    Ok(Json(
        json!({ "employees": employees.len(), "from": input.from, "to": input.to }),
    ))
}
