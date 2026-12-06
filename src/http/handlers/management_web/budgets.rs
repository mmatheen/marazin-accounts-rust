use laravel::http::Created;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::budgets::{self as api, NewBudget};
use crate::http::handlers::payroll_web::units;
use crate::models::{Budget, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let Json(budgets) = api::index(Authenticated(user)).await?;
    Ok(inertia::render(
        "Budgets/Index",
        props! { budgets, units => units().await? },
    ))
}

pub async fn store(user: Authenticated<User>, input: Valid<NewBudget>) -> laravel::Result<Redirect> {
    let Created(budget) = api::store(user, input).await?;
    inertia::flash("toast", "Budget saved.")?;
    Ok(Redirect::to(format!("/accounting/budgets/{}", budget.id)))
}

pub async fn show(Authenticated(user): Authenticated<User>, budget: Budget) -> laravel::Result<Page> {
    let Json(budget) = api::show(Authenticated(user), budget).await?;
    Ok(inertia::render(
        "Budgets/Show",
        props! { budget, units => units().await? },
    ))
}
