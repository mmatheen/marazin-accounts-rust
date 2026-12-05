use laravel::prelude::*;
use laravel::time::civil::Date;

use super::authorize;
use crate::actions::academy::mentor_payouts::{self, NewTimesheet};
use crate::models::academy::{MentorAssignment, MentorTimesheet};
use crate::models::{Action, User};

#[laravel::input]
#[validate(authenticated)]
pub struct SubmitTimesheet {
    #[validate(required, today_or_before)]
    worked_on: Date,
    #[validate(min_value(1), max_value(1440))]
    minutes: i32,
    #[validate(max_length(2000))]
    notes: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    mentor_assignment: MentorAssignment,
) -> laravel::Result<Json<Vec<MentorTimesheet>>> {
    authorize(&user, Action::View).await?;

    let timesheets = MentorTimesheet::query()
        .filter(MentorTimesheet::mentor_assignment_id.eq(mentor_assignment.id))
        .order_by(MentorTimesheet::worked_on.asc())
        .get()
        .await?;

    Ok(Json(timesheets))
}

/// Records hours for an hourly mentor; a manager approves them through `/api/approvals`.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    mentor_assignment: MentorAssignment,
    Valid(input): Valid<SubmitTimesheet>,
) -> laravel::Result<(StatusCode, Json<MentorTimesheet>)> {
    authorize(&user, Action::Create).await?;

    let timesheet = mentor_payouts::submit_timesheet(
        &user,
        &mentor_assignment,
        NewTimesheet {
            worked_on: input.worked_on,
            minutes: input.minutes,
            notes: input.notes,
        },
    )
    .await?;

    Ok((StatusCode::CREATED, Json(timesheet)))
}
