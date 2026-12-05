use laravel::db::Json as JsonColumn;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{Sometimes, invalid};

use super::authorize;
use crate::models::academy::{Course, CourseFee, PlanStep};
use crate::models::{Action, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewCourse {
    #[validate(required, max_length(50), unique(Course::code))]
    code: String,
    #[validate(required, max_length(255))]
    name: String,
    #[validate(min_value(1), max_value(60))]
    duration_months: i32,
    #[validate(required, min_items(1), max_items(20))]
    fees: Vec<CourseFee>,
    #[validate(required, min_items(1), max_items(36))]
    default_plan: Vec<PlanStep>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct EditCourse {
    #[validate(required, max_length(255))]
    name: Sometimes<String>,
    #[validate(min_value(1), max_value(60))]
    duration_months: Sometimes<i32>,
    #[validate(min_items(1), max_items(20))]
    fees: Sometimes<Vec<CourseFee>>,
    #[validate(min_items(1), max_items(36))]
    default_plan: Sometimes<Vec<PlanStep>>,
    active: Sometimes<bool>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<Course>>> {
    authorize(&user, Action::View).await?;

    Ok(Json(Course::query().order_by(Course::code.asc()).get().await?))
}

pub async fn show(Authenticated(user): Authenticated<User>, course: Course) -> laravel::Result<Json<Course>> {
    authorize(&user, Action::View).await?;

    Ok(Json(course))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewCourse>,
) -> laravel::Result<(StatusCode, Json<Course>)> {
    authorize(&user, Action::Create).await?;
    ensure_plan_matches(&input.fees, &input.default_plan)?;

    let course = create!(Course {
        code: input.code,
        name: input.name,
        duration_months: input.duration_months,
        fees: JsonColumn(input.fees),
        default_plan: JsonColumn(input.default_plan),
    })
    .await?;

    Ok((StatusCode::CREATED, Json(course)))
}

/// Fee changes apply to new enrolments only; existing invoices keep the fees they were issued with.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut course: Course,
    Valid(input): Valid<EditCourse>,
) -> laravel::Result<Json<Course>> {
    authorize(&user, Action::Edit).await?;

    let fees = input.fees.present().cloned().unwrap_or_else(|| course.fees.0.clone());
    let plan = input
        .default_plan
        .present()
        .cloned()
        .unwrap_or_else(|| course.default_plan.0.clone());
    ensure_plan_matches(&fees, &plan)?;

    let mut edit = course.update().fees(JsonColumn(fees)).default_plan(JsonColumn(plan));

    if let Some(name) = input.name.present().cloned() {
        edit = edit.name(name);
    }
    if let Some(months) = input.duration_months.present().copied() {
        edit = edit.duration_months(months);
    }
    if let Some(active) = input.active.present().copied() {
        edit = edit.active(active);
    }

    edit.await?;

    Ok(Json(course))
}

fn ensure_plan_matches(fees: &[CourseFee], plan: &[PlanStep]) -> laravel::Result<()> {
    let total: i64 = fees.iter().map(|fee| fee.amount_cents).sum();
    let planned: i64 = plan.iter().map(|step| step.amount_cents).sum();

    if total != planned {
        invalid!(default_plan => format!(
            "The instalments add up to {} but the fees total {}.",
            crate::actions::academy::lkr(planned),
            crate::actions::academy::lkr(total)
        ));
    }

    Ok(())
}
