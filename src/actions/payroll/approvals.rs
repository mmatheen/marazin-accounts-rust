//! Payroll's side of the approval engine: submitting salary changes, leave, loans and attendance corrections, and
//! applying the engine's final decision to the record (spec 3 and 4). Payroll runs are submitted from `runs::submit`.

use laravel::db;
use laravel::model::update;
use laravel::numeric::Decimal;

use crate::approvals::{self, NewApproval};
use crate::models::payroll::{
    ApprovalStatus, AttendanceDay, Employee, Employment, LeaveRequest, PayrollRun, RunStatus, SalaryRevision, StaffLoan,
};
use crate::models::{ApprovalRequest, TransactionType, User};
use crate::support::payroll::money::zero;

use super::attendance;

pub async fn submit_salary_revision(revision: &SalaryRevision, user: &User) -> laravel::Result<()> {
    let employment = Employment::find_or_fail(revision.employment_id).await?;
    let employee = Employee::find_or_fail(employment.employee_id).await?;
    let monthly: Decimal = revision.lines.0.iter().map(|l| l.amount.clone()).sum();

    let request = approvals::submit(
        user,
        NewApproval {
            transaction_type: TransactionType::SalaryChange,
            business_unit_id: employment.business_unit_id,
            amount: monthly.clone(),
            subject_type: "salary_revision".into(),
            subject_id: Some(revision.id),
            summary: format!("Salary for {} from {}: LKR {monthly} a month", employee.full_name, revision.effective_from),
            payload: serde_json::json!({ "employee": employee.full_name, "lines": revision.lines, "reason": revision.reason }),
        },
    )
    .await?;

    let mut revision = SalaryRevision::find_or_fail(revision.id).await?;
    if revision.approval_request_id.is_none() {
        update!(revision {
            approval_request_id: request.id
        })
        .await?;
    }

    Ok(())
}

pub async fn submit_leave_request(request: &LeaveRequest, user: &User) -> laravel::Result<()> {
    let employee = Employee::find_or_fail(request.employee_id).await?;
    let unit = primary_unit(employee.id).await?;

    let approval = approvals::submit(
        user,
        NewApproval {
            transaction_type: TransactionType::LeaveRequest,
            business_unit_id: unit,
            amount: zero(),
            subject_type: "leave_request".into(),
            subject_id: Some(request.id),
            summary: format!("{} days of leave for {} from {}", request.days, employee.full_name, request.starts_on),
            payload: serde_json::json!({ "employee": employee.full_name, "starts_on": request.starts_on, "ends_on": request.ends_on, "reason": request.reason }),
        },
    )
    .await?;

    let mut request = LeaveRequest::find_or_fail(request.id).await?;
    if request.approval_request_id.is_none() {
        update!(request {
            approval_request_id: approval.id
        })
        .await?;
    }

    Ok(())
}

pub async fn submit_staff_loan(loan: &StaffLoan, user: &User) -> laravel::Result<()> {
    let employee = Employee::find_or_fail(loan.employee_id).await?;

    let approval = approvals::submit(
        user,
        NewApproval {
            transaction_type: TransactionType::LoanOrAdvance,
            business_unit_id: loan.business_unit_id,
            amount: loan.amount.clone(),
            subject_type: "staff_loan".into(),
            subject_id: Some(loan.id),
            summary: format!("{:?} of LKR {} for {}", loan.kind, loan.amount, employee.full_name),
            payload: serde_json::json!({ "employee": employee.full_name, "kind": loan.kind, "amount": loan.amount, "instalment": loan.instalment, "reason": loan.reason }),
        },
    )
    .await?;

    let mut loan = StaffLoan::find_or_fail(loan.id).await?;
    if loan.approval_request_id.is_none() {
        update!(loan {
            approval_request_id: approval.id
        })
        .await?;
    }

    Ok(())
}

pub async fn submit_attendance_day(day: &AttendanceDay, user: &User) -> laravel::Result<()> {
    let employee = Employee::find_or_fail(day.employee_id).await?;
    let unit = primary_unit(employee.id).await?;

    let approval = approvals::submit(
        user,
        NewApproval {
            transaction_type: TransactionType::AttendanceCorrection,
            business_unit_id: unit,
            amount: zero(),
            subject_type: "attendance_day".into(),
            subject_id: Some(day.id),
            summary: format!(
                "Attendance for {} on {}: {:?}",
                employee.full_name, day.date, day.status
            ),
            payload: serde_json::json!({ "employee": employee.full_name, "day": day }),
        },
    )
    .await?;

    let mut day = AttendanceDay::find_or_fail(day.id).await?;
    if day.approval_request_id.is_none() {
        update!(day {
            approval_request_id: approval.id
        })
        .await?;
    }

    Ok(())
}

/// Applies a final approval or rejection from the approval engine to the payroll record it is about.
pub async fn apply(request: &ApprovalRequest, approved: bool, reason: Option<&str>) -> laravel::Result<()> {
    let Some(id) = request.subject_id else {
        return Ok(());
    };
    let status = if approved {
        ApprovalStatus::Approved
    } else {
        ApprovalStatus::Rejected
    };
    let reason = reason.map(String::from);

    db::transaction(async |_| {
        match request.subject_type.as_str() {
            "salary_revision" => {
                let mut revision = SalaryRevision::find_or_fail(id).await?;
                update!(revision {
                    status,
                    approval_request_id: request.id,
                    decided_at: laravel::now(),
                    rejection_reason: reason
                })
                .await?;
            }
            "leave_request" => {
                let mut leave = LeaveRequest::find_or_fail(id).await?;
                update!(leave {
                    status,
                    approval_request_id: request.id,
                    decided_at: laravel::now(),
                    rejection_reason: reason
                })
                .await?;
                if approved {
                    attendance::apply_leave(&leave).await?;
                }
            }
            "staff_loan" => {
                let mut loan = StaffLoan::find_or_fail(id).await?;
                update!(loan {
                    status,
                    approval_request_id: request.id,
                    decided_at: laravel::now(),
                    rejection_reason: reason
                })
                .await?;
            }
            "attendance_day" => {
                let mut day = AttendanceDay::find_or_fail(id).await?;
                update!(day {
                    approval_status: status,
                    approval_request_id: request.id,
                    decided_at: laravel::now(),
                    rejection_reason: reason
                })
                .await?;
            }
            "payroll_run" => {
                let mut run = PayrollRun::find_or_fail(id).await?;
                if run.status == RunStatus::PendingApproval {
                    let status = if approved {
                        RunStatus::Approved
                    } else {
                        RunStatus::Rejected
                    };
                    update!(run {
                        status,
                        approval_request_id: request.id,
                        notes: reason.or(run.notes.clone())
                    })
                    .await?;
                }
            }
            _ => {}
        }
        Ok(())
    })
    .await
}

/// The unit that approves things about the person rather than one employment: their oldest employment.
async fn primary_unit(employee_id: u64) -> laravel::Result<u64> {
    Ok(Employment::query()
        .filter(Employment::employee_id.eq(employee_id))
        .order_by(Employment::id.asc())
        .first_or_fail()
        .await?
        .business_unit_id)
}
