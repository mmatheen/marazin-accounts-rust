use laravel::http::Created;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use super::{Person, units};
use crate::http::handlers::payroll::employees::{self as api, EmployeeFilters, NewEmployee};
use crate::http::handlers::payroll::employments::{self as employments_api, NewEmployment};
use crate::http::handlers::payroll::leave_balances::{self as balances_api, BalanceQuery};
use crate::http::handlers::payroll::salary_components as components_api;
use crate::http::handlers::payroll::salary_revisions::{self as revisions_api, NewSalaryRevision};
use crate::http::handlers::payroll::staff_loans::{self as loans_api, LoanFilters};
use crate::models::User;
use crate::models::payroll::{Employee, Employment, SalaryRevision};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let Json(employees) = api::index(Authenticated(user), Query(EmployeeFilters::default())).await?;
    let people: Vec<Person> = employees.iter().map(Person::from).collect();
    Ok(inertia::render(
        "Payroll/Employees/Index",
        props! { employees, people, units => units().await? },
    ))
}

pub async fn store(user: Authenticated<User>, input: Valid<NewEmployee>) -> laravel::Result<Redirect> {
    let Created(employee) = api::store(user, input).await?;
    inertia::flash(
        "toast",
        format!(
            "{} added. Now give them an employment and a salary.",
            employee.full_name
        ),
    )?;
    Ok(Redirect::to(format!("/payroll/employees/{}", employee.id)))
}

#[derive(Serialize)]
struct EmploymentView {
    #[serde(flatten)]
    employment: Employment,
    revisions: Vec<SalaryRevision>,
}

pub async fn show(Authenticated(user): Authenticated<User>, employee: Employee) -> laravel::Result<Page> {
    let Json(employee) = api::show(Authenticated(user.clone()), employee).await?;

    let mut employments = Vec::new();
    for employment in Employment::query()
        .filter(Employment::employee_id.eq(employee.id))
        .order_by(Employment::id.asc())
        .get()
        .await?
    {
        let Json(revisions) = revisions_api::index(Authenticated(user.clone()), employment.clone()).await?;
        employments.push(EmploymentView { employment, revisions });
    }

    let Json(balances) = balances_api::show(
        Authenticated(user.clone()),
        employee.clone(),
        Query(BalanceQuery::default()),
    )
    .await?;
    let filters = LoanFilters {
        employee_id: Some(employee.id),
        ..LoanFilters::default()
    };
    let Json(loans) = loans_api::index(Authenticated(user.clone()), Query(filters)).await?;
    let Json(components) = components_api::index(Authenticated(user)).await?;

    Ok(inertia::render(
        "Payroll/Employees/Show",
        props! { employee, employments, balances, loans, components, units => units().await? },
    ))
}

pub async fn store_employment(
    user: Authenticated<User>,
    employee: Employee,
    input: Valid<NewEmployment>,
) -> laravel::Result<Redirect> {
    let _ = employments_api::store(user, employee, input).await?;
    inertia::flash("toast", "Employment added.")?;
    Ok(Redirect::back())
}

pub async fn store_salary_revision(
    user: Authenticated<User>,
    employment: Employment,
    input: Valid<NewSalaryRevision>,
) -> laravel::Result<Redirect> {
    let Created(revision) = revisions_api::store(user, employment, input).await?;
    let message = match revision.status {
        crate::models::payroll::ApprovalStatus::Approved => "Salary saved and in force.",
        _ => "Salary change sent for approval.",
    };
    inertia::flash("toast", message)?;
    Ok(Redirect::back())
}
