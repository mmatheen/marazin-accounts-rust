use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::people;
use crate::http::handlers::payroll::leave_requests::{self as api, LeaveFilters, NewLeaveRequest};
use crate::http::handlers::payroll::leave_types as types_api;
use crate::models::User;

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<LeaveFilters>,
) -> laravel::Result<Page> {
    let Json(requests) = api::index(Authenticated(user.clone()), Query(filters)).await?;
    let Json(leave_types) = types_api::index(Authenticated(user.clone())).await?;
    Ok(inertia::render(
        "Payroll/Leave/Index",
        props! { requests, leave_types, people => people(&user).await? },
    ))
}

pub async fn store(user: Authenticated<User>, input: Valid<NewLeaveRequest>) -> laravel::Result<Redirect> {
    let _ = api::store(user, input).await?;
    inertia::flash("toast", "Leave request saved.")?;
    Ok(Redirect::back())
}
