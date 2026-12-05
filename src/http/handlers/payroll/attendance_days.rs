use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::{Date, Time};

use super::authorize_for_employee;
use crate::actions::payroll::approvals;
use crate::audit::{self, Entry};
use crate::models::payroll::{ApprovalStatus, AttendanceDay, DayStatus, Employee, Employment};
use crate::models::{Action, Module, User};

#[laravel::query]
#[derive(Default)]
pub struct DayFilters {
    pub from: Option<Date>,
    pub to: Option<Date>,
    pub employee_id: Option<u64>,
    /// `true` lists only days waiting for approval or rejected: the exceptions to clear before payroll.
    #[serde(default)]
    pub exceptions: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DayEntry {
    #[validate(required, exists(Employee::id))]
    pub employee_id: u64,
    #[validate(required)]
    pub date: Date,
    pub status: DayStatus,
    pub first_in: Option<Time>,
    pub last_out: Option<Time>,
    #[serde(default)]
    #[validate(min_value(0), max_value(1440))]
    pub late_minutes: i32,
    #[serde(default)]
    #[validate(min_value(0), max_value(1440))]
    pub ot_minutes: i32,
    #[validate(required, max_length(2000))]
    pub reason: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DayCorrection {
    pub status: DayStatus,
    pub first_in: Option<Time>,
    pub last_out: Option<Time>,
    #[serde(default)]
    #[validate(min_value(0), max_value(1440))]
    pub late_minutes: i32,
    #[serde(default)]
    #[validate(min_value(0), max_value(1440))]
    pub ot_minutes: i32,
    #[validate(required, max_length(2000))]
    pub reason: String,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<DayFilters>,
) -> laravel::Result<Json<Vec<AttendanceDay>>> {
    let units = super::authorize_any(&user, Module::Attendance, Action::View).await?;
    let visible: Vec<u64> = Employment::query()
        .get()
        .await?
        .into_iter()
        .filter(|e| units.includes(e.business_unit_id))
        .map(|e| e.employee_id)
        .collect();

    let mut query = AttendanceDay::query().filter(AttendanceDay::employee_id.is_in(visible));
    if let Some(from) = filters.from {
        query = query.filter(AttendanceDay::date.ge(from));
    }
    if let Some(to) = filters.to {
        query = query.filter(AttendanceDay::date.le(to));
    }
    if let Some(employee) = filters.employee_id {
        query = query.filter(AttendanceDay::employee_id.eq(employee));
    }
    if filters.exceptions {
        query = query.filter(AttendanceDay::approval_status.ne(ApprovalStatus::Approved));
    }
    Ok(Json(
        query
            .order_by(AttendanceDay::date.asc())
            .order_by(AttendanceDay::employee_id.asc())
            .limit(2000)
            .get()
            .await?,
    ))
}

/// A manual day for someone the machine missed. Like any correction it needs a reason and an approval.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<DayEntry>,
) -> laravel::Result<Created<AttendanceDay>> {
    authorize_for_employee(&user, input.employee_id, Module::Attendance, Action::Create).await?;
    let exists = AttendanceDay::query()
        .filter(AttendanceDay::employee_id.eq(input.employee_id))
        .filter(AttendanceDay::date.eq(input.date))
        .exists()
        .await?;
    if exists {
        laravel::validation::invalid!(date => "This day already exists; correct it instead.");
    }

    let day = laravel::db::transaction(async |_| {
        let day = create!(AttendanceDay {
            employee_id: input.employee_id,
            date: input.date,
            status: input.status,
            first_in: input.first_in,
            last_out: input.last_out,
            late_minutes: input.late_minutes,
            ot_minutes: input.ot_minutes,
            source: "manual",
            approval_status: ApprovalStatus::Pending,
            reason: &input.reason,
            edited_by: user.id,
        })
        .await?;
        audit::record(
            Some(&user),
            Entry::new("attendance.entered", "attendance_day", day.id).after(&day),
        )
        .await?;
        approvals::submit_attendance_day(&day, &user).await?;
        Ok(day)
    })
    .await?;

    Ok(Created(AttendanceDay::find_or_fail(day.id).await?))
}

/// Corrects or confirms a day (an exception from the machine, or an earlier entry), with a reason, and sends it for
/// approval. The day is kept as a manual entry, so a later import does not overwrite it.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut attendance_day: AttendanceDay,
    Valid(input): Valid<DayCorrection>,
) -> laravel::Result<Json<AttendanceDay>> {
    authorize_for_employee(&user, attendance_day.employee_id, Module::Attendance, Action::Edit).await?;

    laravel::db::transaction(async |_| {
        let before = attendance_day.clone();
        update!(attendance_day {
            status: input.status,
            first_in: input.first_in,
            last_out: input.last_out,
            late_minutes: input.late_minutes,
            ot_minutes: input.ot_minutes,
            source: "manual",
            approval_status: ApprovalStatus::Pending,
            approval_request_id: None::<u64>,
            reason: &input.reason,
            edited_by: user.id,
        })
        .await?;
        audit::record(
            Some(&user),
            Entry::new("attendance.corrected", "attendance_day", attendance_day.id)
                .before(&before)
                .after(&attendance_day),
        )
        .await?;
        approvals::submit_attendance_day(&attendance_day, &user).await?;
        Ok(())
    })
    .await?;

    attendance_day.refresh().await?;
    Ok(Json(attendance_day))
}
