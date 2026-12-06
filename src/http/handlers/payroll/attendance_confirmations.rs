use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use super::authorize_for_employee;
use crate::actions::payroll::approvals;
use crate::audit::{self, Entry};
use crate::models::payroll::{ApprovalStatus, AttendanceDay};
use crate::models::{Action, Module, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewConfirmation {
    #[validate(required, max_items(500))]
    pub day_ids: Vec<u64>,
    #[validate(required, max_length(2000))]
    pub reason: String,
}

/// Accepts machine exceptions as recorded (late arrivals, for example) and sends each for approval, so a batch of
/// days needs one reason instead of one correction each. The days become manual entries a rebuild won't overwrite.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewConfirmation>,
) -> laravel::Result<Json<serde_json::Value>> {
    let days = AttendanceDay::query()
        .filter(AttendanceDay::id.is_in(input.day_ids.clone()))
        .get()
        .await?;
    if days.len() != input.day_ids.len() {
        invalid!(day_ids => "Some of these days no longer exist.");
    }
    if days
        .iter()
        .any(|day| day.approval_status != ApprovalStatus::Pending || day.approval_request_id.is_some())
    {
        invalid!(day_ids => "Only exceptions not yet sent for approval can be accepted.");
    }
    for day in &days {
        authorize_for_employee(&user, day.employee_id, Module::Attendance, Action::Edit).await?;
    }

    laravel::db::transaction(async |_| {
        for mut day in days.clone() {
            let before = day.clone();
            update!(day {
                source: "manual",
                reason: &input.reason,
                edited_by: user.id,
            })
            .await?;
            audit::record(
                Some(&user),
                Entry::new("attendance.confirmed", "attendance_day", day.id)
                    .before(&before)
                    .after(&day),
            )
            .await?;
            approvals::submit_attendance_day(&day, &user).await?;
        }
        Ok(())
    })
    .await?;

    Ok(Json(json!({ "confirmed": days.len() })))
}
