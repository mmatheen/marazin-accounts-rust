use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;

use super::authorize_for_employee;
use crate::audit::{self, Entry};
use crate::models::payroll::{Employee, LeaveEntitlement, LeaveType};
use crate::models::{Action, Module, User};

#[laravel::input]
#[validate(authenticated)]
pub struct SetEntitlement {
    #[validate(required, exists(LeaveType::id))]
    pub leave_type_id: u64,
    #[validate(required, min_value(2020), max_value(2100))]
    pub year: i32,
    #[validate(required, min_value(0), max_value(366))]
    pub days: Decimal,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    employee: Employee,
) -> laravel::Result<Json<Vec<LeaveEntitlement>>> {
    authorize_for_employee(&user, employee.id, Module::Employees, Action::View).await?;
    Ok(Json(
        LeaveEntitlement::query()
            .filter(LeaveEntitlement::employee_id.eq(employee.id))
            .order_by(LeaveEntitlement::year.desc())
            .get()
            .await?,
    ))
}

/// Sets one leave type's yearly entitlement for the employee, replacing any earlier figure for that year.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    employee: Employee,
    Valid(input): Valid<SetEntitlement>,
) -> laravel::Result<Json<LeaveEntitlement>> {
    authorize_for_employee(&user, employee.id, Module::Employees, Action::Edit).await?;

    let entitlement = LeaveEntitlement::update_or_create(
        LeaveEntitlement::employee_id.eq(employee.id)
            & LeaveEntitlement::leave_type_id.eq(input.leave_type_id)
            & LeaveEntitlement::year.eq(input.year),
        create!(LeaveEntitlement { days: &input.days, .. }),
    )
    .await?;
    audit::record(
        Some(&user),
        Entry::new("leave_entitlement.set", "employee", employee.id).after(&entitlement),
    )
    .await?;

    Ok(Json(entitlement))
}
