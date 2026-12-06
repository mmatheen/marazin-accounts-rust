use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::academy::sales_agents::{self as api, NewSalesAgent};
use crate::http::handlers::academy::sales_targets::{self as targets_api, SetTarget, TargetFilters};
use crate::models::User;

/// Sales agents and the targets their commission is measured against (spec 5.7).
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let Json(agents) = api::index(Authenticated(user.clone())).await?;
    let Json(targets) = targets_api::index(Authenticated(user), Query(TargetFilters::default())).await?;

    Ok(inertia::render("Academy/SalesAgents/Index", props! { agents, targets }))
}

pub async fn store(user: Authenticated<User>, input: Valid<NewSalesAgent>) -> laravel::Result<Redirect> {
    let _ = api::store(user, input).await?;
    inertia::flash("toast", "Sales agent added.")?;

    Ok(Redirect::back())
}

pub async fn store_target(user: Authenticated<User>, input: Valid<SetTarget>) -> laravel::Result<Redirect> {
    let _ = targets_api::store(user, input).await?;
    inertia::flash("toast", "Target set.")?;

    Ok(Redirect::back())
}
