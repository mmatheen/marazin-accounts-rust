use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use super::bank_accounts;
use crate::http::handlers::academy::refund_approvals::{self as approvals_api, RefundApproval};
use crate::http::handlers::academy::refund_payments::{self as payments_api, PayRefund};
use crate::http::handlers::academy::refunds::{self as api, RefundFilters};
use crate::models::User;
use crate::models::academy::{Enrolment, Mentor, MentorAssignment, Refund, Student};

/// Who a refund is for, so the lists can name them.
#[derive(Serialize)]
pub struct EnrolmentLabel {
    id: u64,
    student_id: u64,
    student: String,
    batch_id: u64,
}

#[derive(Serialize)]
pub struct AssignmentChoice {
    id: u64,
    batch_id: u64,
    mentor: String,
}

/// Refunds from request through approval to payout (spec 5.5).
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<RefundFilters>,
) -> laravel::Result<Page> {
    let Json(refunds) = api::index(Authenticated(user), Query(filters)).await?;

    let mut enrolment_ids: Vec<u64> = refunds.iter().map(|refund| refund.enrolment_id).collect();
    enrolment_ids.sort_unstable();
    enrolment_ids.dedup();

    let enrolments = Enrolment::query()
        .filter(Enrolment::id.is_in(enrolment_ids))
        .get()
        .await?;
    let students = Student::query()
        .filter(
            Student::id.is_in(
                enrolments
                    .iter()
                    .map(|enrolment| enrolment.student_id)
                    .collect::<Vec<_>>(),
            ),
        )
        .get()
        .await?;
    let enrolments: Vec<EnrolmentLabel> = enrolments
        .iter()
        .map(|enrolment| EnrolmentLabel {
            id: enrolment.id,
            student_id: enrolment.student_id,
            student: students
                .iter()
                .find(|student| student.id == enrolment.student_id)
                .map(|student| format!("{} ({})", student.name, student.student_no))
                .unwrap_or_default(),
            batch_id: enrolment.batch_id,
        })
        .collect();

    let mentors = Mentor::query().get().await?;
    let assignments: Vec<AssignmentChoice> = MentorAssignment::query()
        .order_by(MentorAssignment::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|assignment| AssignmentChoice {
            id: assignment.id,
            batch_id: assignment.batch_id,
            mentor: mentors
                .iter()
                .find(|mentor| mentor.id == assignment.mentor_id)
                .map(|mentor| mentor.name.clone())
                .unwrap_or_default(),
        })
        .collect();

    Ok(inertia::render(
        "Academy/Refunds/Index",
        props! { refunds, enrolments, assignments, bank_accounts => bank_accounts().await? },
    ))
}

pub async fn store_approval(
    user: Authenticated<User>,
    refund: Refund,
    input: Valid<RefundApproval>,
) -> laravel::Result<Redirect> {
    let _ = approvals_api::store(user, refund, input).await?;
    inertia::flash("toast", "Approval recorded.")?;

    Ok(Redirect::back())
}

pub async fn store_payment(
    user: Authenticated<User>,
    refund: Refund,
    input: Valid<PayRefund>,
) -> laravel::Result<Redirect> {
    let _ = payments_api::store(user, refund, input).await?;
    inertia::flash("toast", "Refund paid.")?;

    Ok(Redirect::back())
}
