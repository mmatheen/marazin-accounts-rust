use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::payroll_web::units;
use crate::http::handlers::period_actuals::{self as api, ActualsFilter, MonthFigures};
use crate::models::User;

/// Monthly figures that investor statements, budgets and the dashboard read until the ledger and Academy feed them.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filter): Query<ActualsFilter>,
) -> laravel::Result<Page> {
    let Json(actuals) = api::index(Authenticated(user), Query(filter)).await?;
    Ok(inertia::render(
        "Reports/MonthlyFigures",
        props! { actuals, units => units().await? },
    ))
}

pub async fn store(user: Authenticated<User>, input: Valid<MonthFigures>) -> laravel::Result<Redirect> {
    let _ = api::store(user, input).await?;
    inertia::flash("toast", "Figures saved.")?;
    Ok(Redirect::back())
}
