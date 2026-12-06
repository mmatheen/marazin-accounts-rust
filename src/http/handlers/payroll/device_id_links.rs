use laravel::prelude::*;
use laravel::validation::invalid;

use super::authorize_for_employee;
use crate::actions::payroll::attendance;
use crate::audit::{self, Entry};
use crate::models::payroll::Employee;
use crate::models::{Action, Module, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewLink {
    #[validate(required, max_length(32))]
    pub device_user_id: String,
    #[validate(required, exists(Employee::id))]
    pub employee_id: u64,
}

/// Links an unmatched fingerprint ID to an employee and builds their days from the punches already imported.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewLink>,
) -> laravel::Result<Json<Employee>> {
    authorize_for_employee(&user, input.employee_id, Module::Attendance, Action::Edit).await?;
    let mut employee = Employee::find_or_fail(input.employee_id).await?;
    if let Some(current) = employee
        .attendance_device_user_id
        .as_deref()
        .filter(|id| *id != input.device_user_id)
    {
        invalid!(employee_id => format!("This person already has fingerprint ID {current}."));
    }
    let taken = Employee::query()
        .filter(Employee::attendance_device_user_id.eq(&input.device_user_id))
        .filter(Employee::id.ne(employee.id))
        .exists()
        .await?;
    if taken {
        invalid!(device_user_id => "Another person already has this fingerprint ID.");
    }

    let before = employee.clone();
    attendance::link_device_id(&mut employee, &input.device_user_id).await?;
    audit::record(
        Some(&user),
        Entry::new("employee.device_id_linked", "employee", employee.id)
            .before(&before)
            .after(&employee),
    )
    .await?;
    Ok(Json(employee))
}
