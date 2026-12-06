use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::{agent_choices, batch_choices};
use crate::http::handlers::academy::students::{self as api, EditStudent, NewStudent, StudentFilters};
use crate::models::User;
use crate::models::academy::Student;

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<StudentFilters>,
) -> laravel::Result<Page> {
    let search = filters.search.clone().unwrap_or_default();
    let Json(students) = api::index(Authenticated(user), Query(filters)).await?;

    Ok(inertia::render("Academy/Students/Index", props! { students, search }))
}

pub async fn show(Authenticated(user): Authenticated<User>, student: Student) -> laravel::Result<Page> {
    let Json(account) = api::show(Authenticated(user), student).await?;

    Ok(inertia::render(
        "Academy/Students/Show",
        props! { account, batches => batch_choices().await?, agents => agent_choices().await? },
    ))
}

pub async fn store(user: Authenticated<User>, input: Valid<NewStudent>) -> laravel::Result<Redirect> {
    let (_, Json(student)) = api::store(user, input).await?;
    inertia::flash("toast", format!("{} added as {}.", student.name, student.student_no))?;

    Ok(Redirect::to(format!("/academy/students/{}", student.id)))
}

pub async fn update(
    user: Authenticated<User>,
    student: Student,
    input: Valid<EditStudent>,
) -> laravel::Result<Redirect> {
    let _ = api::update(user, student, input).await?;
    inertia::flash("toast", "Student details saved.")?;

    Ok(Redirect::back())
}
