use laravel::http::Created;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;

use super::authorize_for_employee;
use crate::actions::payroll::approvals;
use crate::audit::{self, Entry};
use crate::models::payroll::{ApprovalStatus, Employee, Employment, LeaveRequest, LeaveType};
use crate::models::{Action, Module, User};

#[laravel::query]
#[derive(Default)]
pub struct LeaveFilters {
    pub employee_id: Option<u64>,
    pub status: Option<ApprovalStatus>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewLeaveRequest {
    #[validate(required, exists(Employee::id))]
    pub employee_id: u64,
    #[validate(required, exists(LeaveType::id))]
    pub leave_type_id: u64,
    #[validate(required)]
    pub starts_on: Date,
    #[validate(required, after_or_equal(starts_on))]
    pub ends_on: Date,
    /// Working days of leave; 0.5 for a half day.
    #[validate(required, min_value(0.5), max_value(366), multiple_of(0.5))]
    pub days: Decimal,
    #[validate(required, max_length(2000))]
    pub reason: String,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<LeaveFilters>,
) -> laravel::Result<Json<Vec<LeaveRequest>>> {
    let units = super::authorize_any(&user, Module::Employees, Action::View).await?;
    let visible: Vec<u64> = Employment::query()
        .get()
        .await?
        .into_iter()
        .filter(|e| units.includes(e.business_unit_id))
        .map(|e| e.employee_id)
        .collect();

    let mut query = LeaveRequest::query().filter(LeaveRequest::employee_id.is_in(visible));
    if let Some(employee) = filters.employee_id {
        query = query.filter(LeaveRequest::employee_id.eq(employee));
    }
    if let Some(status) = filters.status {
        query = query.filter(LeaveRequest::status.eq(status));
    }
    Ok(Json(query.order_by(LeaveRequest::starts_on.desc()).get().await?))
}

/// Records a leave request and sends it for approval. Approved leave feeds the payroll automatically (spec 4.3).
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewLeaveRequest>,
) -> laravel::Result<Created<LeaveRequest>> {
    authorize_for_employee(&user, input.employee_id, Module::Employees, Action::Create).await?;

    let request = laravel::db::transaction(async |_| {
        let request = create!(LeaveRequest {
            employee_id: input.employee_id,
            leave_type_id: input.leave_type_id,
            starts_on: input.starts_on,
            ends_on: input.ends_on,
            days: &input.days,
            reason: &input.reason,
            requested_by: user.id,
        })
        .await?;
        audit::record(
            Some(&user),
            Entry::new("leave.requested", "leave_request", request.id).after(&request),
        )
        .await?;
        approvals::submit_leave_request(&request, &user).await?;
        Ok(request)
    })
    .await?;

    Ok(Created(LeaveRequest::find_or_fail(request.id).await?))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    leave_request: LeaveRequest,
) -> laravel::Result<Json<LeaveRequest>> {
    authorize_for_employee(&user, leave_request.employee_id, Module::Employees, Action::View).await?;
    Ok(Json(leave_request))
}
