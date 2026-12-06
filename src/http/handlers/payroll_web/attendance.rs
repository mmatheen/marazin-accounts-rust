use laravel::http::Created;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::people;
use crate::http::handlers::payroll::attendance_builds::{self as builds_api, NewBuild};
use crate::http::handlers::payroll::attendance_confirmations::{self as confirmations_api, NewConfirmation};
use crate::http::handlers::payroll::attendance_days::{self as days_api, DayCorrection, DayEntry, DayFilters};
use crate::http::handlers::payroll::attendance_imports::{self as imports_api, NewImport};
use crate::http::handlers::payroll::device_id_links::{self as links_api, NewLink};
use crate::http::handlers::payroll::unmatched_device_ids as unmatched_api;
use crate::models::User;
use crate::models::payroll::AttendanceDay;

/// The days waiting for approval or rejected, which have to be cleared before payroll, and recent imports.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(mut filters): Query<DayFilters>,
) -> laravel::Result<Page> {
    filters.exceptions = true;
    let Json(exceptions) = days_api::index(Authenticated(user.clone()), Query(filters)).await?;
    let Json(imports) = imports_api::index(Authenticated(user.clone())).await?;
    let Json(unmatched) = unmatched_api::index(Authenticated(user.clone())).await?;
    Ok(inertia::render(
        "Payroll/Attendance/Index",
        props! { exceptions, imports, unmatched, people => people(&user).await? },
    ))
}

pub async fn store_import(user: Authenticated<User>, input: Valid<NewImport>) -> laravel::Result<Redirect> {
    let Created(import) = imports_api::store(user, input).await?;
    let mut message = format!("Read {} punches from {}.", import.punch_count, import.file_name);
    if import.unmapped_count > 0 {
        message.push_str(&format!(
            " {} punches belong to device IDs no employee has: {}.",
            import.unmapped_count,
            import.unmapped_device_ids.0.join(", ")
        ));
    }
    inertia::flash("toast", message)?;
    Ok(Redirect::back())
}

pub async fn store_build(user: Authenticated<User>, input: Valid<NewBuild>) -> laravel::Result<Redirect> {
    let _ = builds_api::store(user, input).await?;
    inertia::flash("toast", "Attendance rebuilt from the punches.")?;
    Ok(Redirect::back())
}

pub async fn update_day(
    user: Authenticated<User>,
    attendance_day: AttendanceDay,
    input: Valid<DayCorrection>,
) -> laravel::Result<Redirect> {
    let _ = days_api::update(user, attendance_day, input).await?;
    inertia::flash("toast", "Correction saved.")?;
    Ok(Redirect::back())
}

pub async fn store_day(user: Authenticated<User>, input: Valid<DayEntry>) -> laravel::Result<Redirect> {
    let _ = days_api::store(user, input).await?;
    inertia::flash("toast", "Day saved.")?;
    Ok(Redirect::back())
}

pub async fn store_confirmation(user: Authenticated<User>, input: Valid<NewConfirmation>) -> laravel::Result<Redirect> {
    let Json(result) = confirmations_api::store(user, input).await?;
    inertia::flash(
        "toast",
        format!("{} days sent for approval as recorded.", result["confirmed"]),
    )?;
    Ok(Redirect::back())
}

pub async fn store_link(user: Authenticated<User>, input: Valid<NewLink>) -> laravel::Result<Redirect> {
    let Json(employee) = links_api::store(user, input).await?;
    inertia::flash(
        "toast",
        format!(
            "Fingerprint ID linked to {}; their days were built from the punches.",
            employee.display_name()
        ),
    )?;
    Ok(Redirect::back())
}
