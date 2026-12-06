//! Payroll screens. Each handler renders an Inertia page or handles a form by calling the matching JSON handler in
//! `handlers::payroll`, so permissions, validation and audit stay in one place; these only shape props and redirect.

pub mod approval_rules;
pub mod attendance;
pub mod employees;
pub mod leave;
pub mod loans;
pub mod pay_rules;
pub mod reports;
pub mod runs;
pub mod statutory;

use laravel::prelude::*;
use serde::Serialize;

use super::payroll::employees::{self as api, EmployeeFilters};
use crate::models::payroll::Employee;
use crate::models::{BusinessUnit, User};

/// What a select box or a table needs to name a person.
#[derive(Serialize)]
pub struct Person {
    pub id: u64,
    pub employee_no: String,
    pub name: String,
}

impl From<&Employee> for Person {
    fn from(employee: &Employee) -> Self {
        Person {
            id: employee.id,
            employee_no: employee.employee_no.clone(),
            name: employee.display_name().to_owned(),
        }
    }
}

/// The people this user may see, for selects and name lookups.
pub async fn people(user: &User) -> laravel::Result<Vec<Person>> {
    let Json(employees) = api::index(Authenticated(user.clone()), Query(EmployeeFilters::default())).await?;
    Ok(employees.iter().map(Person::from).collect())
}

#[derive(Serialize)]
pub struct Unit {
    pub id: u64,
    pub code: String,
    pub name: String,
}

pub async fn units() -> laravel::Result<Vec<Unit>> {
    Ok(BusinessUnit::query()
        .order_by(BusinessUnit::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|unit| Unit {
            id: unit.id,
            code: unit.code,
            name: unit.name,
        })
        .collect())
}
