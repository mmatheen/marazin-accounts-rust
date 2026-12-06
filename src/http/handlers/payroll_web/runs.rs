use laravel::http::Created;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::{people, units};
use crate::http::handlers::payroll::payroll_run_inputs::{self as inputs_api, NewInput};
use crate::http::handlers::payroll::payroll_runs::{self as api, NewRun, RunFilters};
use crate::http::handlers::payroll::{
    payroll_run_calculations, payroll_run_locks, payroll_run_submissions, payslip_deliveries, salary_components,
};
use crate::models::User;
use crate::models::payroll::{PayrollRun, RunStatus};

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<RunFilters>,
) -> laravel::Result<Page> {
    let Json(runs) = api::index(Authenticated(user.clone()), Query(filters)).await?;
    Ok(inertia::render(
        "Payroll/Runs/Index",
        props! { runs, people => people(&user).await?, units => units().await? },
    ))
}

pub async fn store(user: Authenticated<User>, input: Valid<NewRun>) -> laravel::Result<Redirect> {
    let Created(run) = api::store(user, input).await?;
    Ok(Redirect::to(format!("/payroll/runs/{}", run.id)))
}

pub async fn show(Authenticated(user): Authenticated<User>, payroll_run: PayrollRun) -> laravel::Result<Page> {
    let Json(detail) = api::show(Authenticated(user.clone()), payroll_run.clone()).await?;
    let Json(inputs) = inputs_api::index(Authenticated(user.clone()), payroll_run).await?;
    let Json(components) = salary_components::index(Authenticated(user.clone())).await?;
    Ok(inertia::render(
        "Payroll/Runs/Show",
        props! { run => detail, inputs, components, people => people(&user).await?, units => units().await? },
    ))
}

pub async fn destroy(user: Authenticated<User>, payroll_run: PayrollRun) -> laravel::Result<Redirect> {
    let _ = api::destroy(user, payroll_run).await?;
    inertia::flash("toast", "Run deleted.")?;
    Ok(Redirect::to("/payroll/runs"))
}

pub async fn store_input(
    user: Authenticated<User>,
    payroll_run: PayrollRun,
    input: Valid<NewInput>,
) -> laravel::Result<Redirect> {
    let _ = inputs_api::store(user, payroll_run, input).await?;
    Ok(Redirect::back())
}

pub async fn destroy_input(
    user: Authenticated<User>,
    payroll_run: PayrollRun,
    params: Params<(u64, u64)>,
) -> laravel::Result<Redirect> {
    let _ = inputs_api::destroy(user, payroll_run, params).await?;
    Ok(Redirect::back())
}

pub async fn calculate(user: Authenticated<User>, payroll_run: PayrollRun) -> laravel::Result<Redirect> {
    let _ = payroll_run_calculations::store(user, payroll_run).await?;
    inertia::flash(
        "toast",
        "Run calculated. Check the changes against last month before submitting.",
    )?;
    Ok(Redirect::back())
}

pub async fn submit(user: Authenticated<User>, payroll_run: PayrollRun) -> laravel::Result<Redirect> {
    let Json(run) = payroll_run_submissions::store(user, payroll_run).await?;
    let message = match run.status {
        RunStatus::Approved => "Run approved. Lock it to recover loans and release the outputs.",
        _ => "Run sent for approval.",
    };
    inertia::flash("toast", message)?;
    Ok(Redirect::back())
}

pub async fn lock(user: Authenticated<User>, payroll_run: PayrollRun) -> laravel::Result<Redirect> {
    let _ = payroll_run_locks::store(user, payroll_run).await?;
    inertia::flash(
        "toast",
        "Run locked. Payslips, the bank file and the journal are ready.",
    )?;
    Ok(Redirect::back())
}

pub async fn deliver(user: Authenticated<User>, payroll_run: PayrollRun) -> laravel::Result<Redirect> {
    let Json(summary) = payslip_deliveries::store(user, payroll_run).await?;
    inertia::flash(
        "toast",
        format!(
            "Payslips: {} emailed, {} to send on WhatsApp by hand, {} with no email or WhatsApp number.",
            summary["emailed"], summary["whatsapp_pending"], summary["no_contact"]
        ),
    )?;
    Ok(Redirect::back())
}
