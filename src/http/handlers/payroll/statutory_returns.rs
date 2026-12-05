use laravel::prelude::*;

use super::{ReportQuery, authorize_any, respond};
use crate::actions::payroll::reports;
use crate::models::{Action, Module, User};

/// `epf`, `etf` or `apit` for a month (`?period=2026-11`), from every locked run of that month across both units,
/// since Marazin files as one employer.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(kind): Params<String>,
    Query(query): Query<ReportQuery>,
) -> laravel::Result<Response> {
    authorize_any(&user, Module::Payroll, Action::Export).await?;
    let period = query.period()?;
    let report = match kind.as_str() {
        "epf" => reports::epf_return(period).await?,
        "etf" => reports::etf_return(period).await?,
        "apit" => reports::apit_schedule(period).await?,
        _ => return Err(laravel::abort(404)),
    };
    Ok(respond(
        report,
        &query,
        &format!("{kind}-return-{}", period.strftime("%Y-%m")),
    ))
}
