use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::{Date, Time};
use laravel::validation::Sometimes;

use super::authorize_for_employee;
use crate::audit::{self, Entry};
use crate::models::payroll::{Employee, EmployeeType, Employment, PayslipChannel};
use crate::models::{Action, Module, User};

#[laravel::query]
#[derive(Default)]
pub struct EmployeeFilters {
    pub unit: Option<u64>,
    pub search: Option<String>,
    #[serde(default)]
    pub include_leavers: bool,
}

#[laravel::input(fills = Employee)]
#[validate(authenticated)]
pub struct NewEmployee {
    #[validate(required, max_length(32), unique(Employee::employee_no))]
    pub employee_no: String,
    #[validate(required, max_length(255))]
    pub full_name: String,
    #[validate(max_length(255))]
    pub name_with_initials: Option<String>,
    #[transform(uppercase)]
    #[validate(required, max_length(12), unique(Employee::nic))]
    pub nic: String,
    #[validate(max_length(32))]
    pub epf_number: Option<String>,
    pub bank_name: Option<String>,
    #[validate(max_length(8))]
    pub bank_code: Option<String>,
    #[validate(max_length(8))]
    pub branch_code: Option<String>,
    #[validate(max_length(32))]
    pub account_number: Option<String>,
    #[validate(email)]
    pub email: Option<String>,
    #[validate(max_length(20))]
    pub whatsapp_number: Option<String>,
    pub payslip_channel: Sometimes<PayslipChannel>,
    pub employee_type: Sometimes<EmployeeType>,
    #[validate(required)]
    pub joined_on: Date,
    #[validate(max_length(32), unique(Employee::attendance_device_user_id))]
    pub attendance_device_user_id: Option<String>,
    pub shift_start: Sometimes<Time>,
    pub shift_end: Sometimes<Time>,
    #[validate(min_value(0), max_value(240))]
    pub grace_minutes: Sometimes<i32>,
    #[validate(min_value(0), max_value(720))]
    pub half_day_after_minutes: Sometimes<i32>,
    #[validate(min_value(0), max_value(720))]
    pub ot_after_minutes: Sometimes<i32>,
    #[fill(skip)]
    #[validate(each(min_value(1), max_value(7)))]
    pub weekly_off_days: Sometimes<Vec<i8>>,
}

#[laravel::input(fills = Employee)]
#[validate(authenticated)]
pub struct EditEmployee {
    #[validate(required, max_length(255))]
    pub full_name: Sometimes<String>,
    pub name_with_initials: Sometimes<Option<String>>,
    pub epf_number: Sometimes<Option<String>>,
    pub bank_name: Sometimes<Option<String>>,
    pub bank_code: Sometimes<Option<String>>,
    pub branch_code: Sometimes<Option<String>>,
    pub account_number: Sometimes<Option<String>>,
    #[validate(email)]
    pub email: Sometimes<Option<String>>,
    pub whatsapp_number: Sometimes<Option<String>>,
    pub payslip_channel: Sometimes<PayslipChannel>,
    pub employee_type: Sometimes<EmployeeType>,
    pub resigned_on: Sometimes<Option<Date>>,
    pub last_working_day: Sometimes<Option<Date>>,
    #[validate(unique(Employee::attendance_device_user_id, ignore = route("employee")))]
    pub attendance_device_user_id: Sometimes<Option<String>>,
    pub shift_start: Sometimes<Time>,
    pub shift_end: Sometimes<Time>,
    #[validate(min_value(0), max_value(240))]
    pub grace_minutes: Sometimes<i32>,
    #[validate(min_value(0), max_value(720))]
    pub half_day_after_minutes: Sometimes<i32>,
    #[validate(min_value(0), max_value(720))]
    pub ot_after_minutes: Sometimes<i32>,
    #[fill(skip)]
    #[validate(each(min_value(1), max_value(7)))]
    pub weekly_off_days: Sometimes<Vec<i8>>,
}

/// Employees with an employment in a unit the user may view, newest first.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<EmployeeFilters>,
) -> laravel::Result<Json<Vec<Employee>>> {
    let units = super::authorize_any(&user, Module::Employees, Action::View).await?;
    let employments = Employment::query().get().await?;
    let visible: Vec<u64> = employments
        .iter()
        .filter(|e| units.includes(e.business_unit_id) && filters.unit.is_none_or(|unit| unit == e.business_unit_id))
        .map(|e| e.employee_id)
        .collect();

    let mut query = Employee::query()
        .filter(Employee::id.is_in(visible))
        .with(Employee::employments);
    if !filters.include_leavers {
        query = query.filter(Employee::last_working_day.is_null());
    }
    if let Some(search) = filters.search.filter(|s| !s.is_empty()) {
        query = query.filter(
            Employee::full_name.contains(&search)
                | Employee::employee_no.contains(&search)
                | Employee::nic.contains(&search),
        );
    }

    Ok(Json(query.order_by(Employee::employee_no.asc()).get().await?))
}

/// New staff are created first, then given an employment in each unit they work for.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewEmployee>,
) -> laravel::Result<Created<Employee>> {
    super::authorize_any(&user, Module::Employees, Action::Create).await?;

    let employee = laravel::db::transaction(async |_| {
        let mut employee = create!(Employee { ..&input }).await?;
        if let Sometimes::Present(days) = &input.weekly_off_days {
            update!(employee {
                weekly_off_days: laravel::db::Json(days.clone())
            })
            .await?;
        }
        audit::record(
            Some(&user),
            Entry::new("employee.created", "employee", employee.id).after(&employee),
        )
        .await?;
        Ok(employee)
    })
    .await?;

    Ok(Created(employee))
}

pub async fn show(Authenticated(user): Authenticated<User>, employee: Employee) -> laravel::Result<Json<Employee>> {
    authorize_for_employee(&user, employee.id, Module::Employees, Action::View).await?;
    let employee = Employee::query()
        .with(Employee::employments)
        .find_or_fail(employee.id)
        .await?;
    Ok(Json(employee))
}

/// Personal, bank and shift details. Setting `last_working_day` starts a resignation: the run for that month pays
/// up to that day and recovers open loans and advances in full.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut employee: Employee,
    Valid(input): Valid<EditEmployee>,
) -> laravel::Result<Json<Employee>> {
    authorize_for_employee(&user, employee.id, Module::Employees, Action::Edit).await?;

    laravel::db::transaction(async |_| {
        let before = employee.clone();
        update!(employee { ..&input }).await?;
        if let Sometimes::Present(days) = &input.weekly_off_days {
            update!(employee {
                weekly_off_days: laravel::db::Json(days.clone())
            })
            .await?;
        }
        audit::record(
            Some(&user),
            Entry::new("employee.updated", "employee", employee.id)
                .before(&before)
                .after(&employee),
        )
        .await?;
        Ok(())
    })
    .await?;

    Ok(Json(employee))
}
