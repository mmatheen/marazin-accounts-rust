use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::{batch_choices, employees};
use crate::http::handlers::academy::mentor_assignments::{self as assignments_api, AssignMentor, AssignmentFilters};
use crate::http::handlers::academy::mentors::{self as api, NewMentor};
use crate::models::User;

/// Mentors, and what each is paid on each batch (spec 5.6).
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let Json(mentors) = api::index(Authenticated(user.clone())).await?;
    let Json(assignments) = assignments_api::index(Authenticated(user), Query(AssignmentFilters::default())).await?;

    Ok(inertia::render(
        "Academy/Mentors/Index",
        props! { mentors, assignments, batches => batch_choices().await?, employees => employees().await? },
    ))
}

pub async fn store(user: Authenticated<User>, input: Valid<NewMentor>) -> laravel::Result<Redirect> {
    let _ = api::store(user, input).await?;
    inertia::flash("toast", "Mentor added.")?;

    Ok(Redirect::back())
}

pub async fn store_assignment(user: Authenticated<User>, input: Valid<AssignMentor>) -> laravel::Result<Redirect> {
    let _ = assignments_api::store(user, input).await?;
    inertia::flash("toast", "Mentor assigned to the batch.")?;

    Ok(Redirect::back())
}
