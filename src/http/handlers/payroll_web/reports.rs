use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::{people, units};
use crate::http::handlers::payroll::payroll_runs::{self as runs_api, RunFilters};
use crate::models::User;
use crate::models::payroll::RunStatus;

/// Downloads for statutory returns, certificates and reports; the files come from the JSON handlers' CSV and PDF
/// responses, routed on the web side too.
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let Json(runs) = runs_api::index(Authenticated(user.clone()), Query(RunFilters::default())).await?;
    let locked: Vec<_> = runs.into_iter().filter(|run| run.status == RunStatus::Locked).collect();
    Ok(inertia::render(
        "Payroll/Reports/Index",
        props! { runs => locked, people => people(&user).await?, units => units().await? },
    ))
}
