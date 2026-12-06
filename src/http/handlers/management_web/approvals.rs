use laravel::inertia;
use laravel::prelude::*;

use crate::http::handlers::approval_decisions::{self as api, Rejection};
use crate::models::User;

/// Approve from the web dashboard; the request moves to its next level or is granted.
pub async fn approve(user: Authenticated<User>, id: Params<u64>) -> laravel::Result<Redirect> {
    let _ = api::approve(user, id).await?;
    inertia::flash("toast", "Approved.")?;
    Ok(Redirect::back())
}

pub async fn reject(user: Authenticated<User>, id: Params<u64>, input: Valid<Rejection>) -> laravel::Result<Redirect> {
    let _ = api::reject(user, id, input).await?;
    inertia::flash("toast", "Rejected.")?;
    Ok(Redirect::back())
}
