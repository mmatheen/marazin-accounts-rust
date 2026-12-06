//! Academy screens. Each handler renders an Inertia page or handles a form by calling the matching JSON handler in
//! `handlers::academy`, so permissions, validation and audit stay in one place; these only shape props and redirect.

pub mod collections;
pub mod courses;
pub mod enrolments;
pub mod mentors;
pub mod pay;
pub mod refunds;
pub mod sales_agents;
pub mod students;

use serde::Serialize;

use crate::actions::academy;
use crate::models::academy::{Batch, Course, SalesAgent};
use crate::models::payroll::Employee;
use crate::models::{Location, MoneyAccount, MoneyAccountKind, User};

/// A named choice for a select box.
#[derive(Serialize)]
pub struct Choice {
    pub id: u64,
    pub name: String,
}

#[derive(Serialize)]
pub struct BatchChoice {
    pub id: u64,
    pub code: String,
    pub course_id: u64,
}

pub async fn batch_choices() -> laravel::Result<Vec<BatchChoice>> {
    Ok(Batch::query()
        .order_by(Batch::starts_on.desc())
        .get()
        .await?
        .into_iter()
        .map(|batch| BatchChoice {
            id: batch.id,
            code: batch.code,
            course_id: batch.course_id,
        })
        .collect())
}

pub async fn course_choices() -> laravel::Result<Vec<Choice>> {
    Ok(Course::query()
        .order_by(Course::code.asc())
        .get()
        .await?
        .into_iter()
        .map(|course| Choice {
            id: course.id,
            name: format!("{} · {}", course.code, course.name),
        })
        .collect())
}

pub async fn agent_choices() -> laravel::Result<Vec<Choice>> {
    Ok(SalesAgent::query()
        .order_by(SalesAgent::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|agent| Choice {
            id: agent.id,
            name: agent.name,
        })
        .collect())
}

/// People on payroll, for linking a staff mentor or agent to their employee record.
pub async fn employees() -> laravel::Result<Vec<Choice>> {
    Ok(Employee::query()
        .order_by(Employee::employee_no.asc())
        .get()
        .await?
        .iter()
        .map(|employee| Choice {
            id: employee.id,
            name: format!("{} ({})", employee.display_name(), employee.employee_no),
        })
        .collect())
}

/// The Academy's active bank accounts from the banking module.
pub async fn bank_accounts() -> laravel::Result<Vec<Choice>> {
    let unit = academy::unit().await?;

    Ok(MoneyAccount::query()
        .filter(MoneyAccount::business_unit_id.eq(unit.id))
        .filter(MoneyAccount::kind.eq(MoneyAccountKind::Bank))
        .filter(MoneyAccount::is_active.eq(true))
        .order_by(MoneyAccount::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|money| Choice {
            id: money.id,
            name: money.name,
        })
        .collect())
}

pub async fn locations() -> laravel::Result<Vec<Choice>> {
    let unit = academy::unit().await?;

    Ok(Location::query()
        .filter(Location::business_unit_id.eq(unit.id))
        .order_by(Location::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|location| Choice {
            id: location.id,
            name: location.name,
        })
        .collect())
}

/// Colleagues cash can be handed to.
pub async fn colleagues(user: &User) -> laravel::Result<Vec<Choice>> {
    Ok(User::query()
        .filter(User::id.ne(user.id))
        .order_by(User::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|user| Choice {
            id: user.id,
            name: user.name,
        })
        .collect())
}
