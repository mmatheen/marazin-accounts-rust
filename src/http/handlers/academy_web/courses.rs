use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use super::locations;
use crate::http::handlers::academy::batches::{self as batches_api, BatchFilters, NewBatch};
use crate::http::handlers::academy::courses::{self as api, NewCourse};
use crate::models::User;
use crate::models::academy::{Batch, Course, Enrolment, EnrolmentStatus, Invoice, Payment, Student};

/// Courses with their fees and default plans, and the batches that run them.
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let Json(courses) = api::index(Authenticated(user.clone())).await?;
    let Json(batches) = batches_api::index(Authenticated(user), Query(BatchFilters::default())).await?;

    Ok(inertia::render(
        "Academy/Courses/Index",
        props! { courses, batches, locations => locations().await? },
    ))
}

pub async fn store(user: Authenticated<User>, input: Valid<NewCourse>) -> laravel::Result<Redirect> {
    let (_, Json(course)) = api::store(user, input).await?;
    inertia::flash("toast", format!("Course {} added.", course.code))?;

    Ok(Redirect::back())
}

pub async fn store_batch(user: Authenticated<User>, input: Valid<NewBatch>) -> laravel::Result<Redirect> {
    let (_, Json(batch)) = batches_api::store(user, input).await?;
    inertia::flash("toast", format!("Batch {} added.", batch.code))?;

    Ok(Redirect::back())
}

#[derive(Serialize)]
pub struct BatchStudent {
    enrolment_id: u64,
    student_id: u64,
    student: String,
    status: EnrolmentStatus,
    invoice_number: String,
    revenue_cents: i64,
    revenue_billed_cents: i64,
    revenue_recognised_cents: i64,
    collected_cents: i64,
}

/// A batch's students with what was earned (accrual) and what was collected (cash).
pub async fn show_batch(Authenticated(user): Authenticated<User>, batch: Batch) -> laravel::Result<Page> {
    let Json(batch) = batches_api::show(Authenticated(user), batch).await?;
    let course = Course::find_or_fail(batch.course_id).await?;
    let enrolments = Enrolment::query()
        .filter(Enrolment::batch_id.eq(batch.id))
        .order_by(Enrolment::id.asc())
        .get()
        .await?;
    let enrolment_ids: Vec<u64> = enrolments.iter().map(|enrolment| enrolment.id).collect();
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
    let invoices = Invoice::query()
        .filter(Invoice::enrolment_id.is_in(enrolment_ids.clone()))
        .get()
        .await?;
    let receipts = Payment::query()
        .filter(Payment::enrolment_id.is_in(enrolment_ids))
        .order_by(Payment::received_on.desc())
        .get()
        .await?;

    let rows: Vec<BatchStudent> = enrolments
        .iter()
        .filter_map(|enrolment| {
            let invoice = invoices.iter().find(|invoice| invoice.enrolment_id == enrolment.id)?;
            let student = students.iter().find(|student| student.id == enrolment.student_id)?;

            Some(BatchStudent {
                enrolment_id: enrolment.id,
                student_id: student.id,
                student: format!("{} ({})", student.name, student.student_no),
                status: enrolment.status,
                invoice_number: invoice.number.clone(),
                revenue_cents: invoice.revenue_cents,
                revenue_billed_cents: invoice.revenue_billed_cents,
                revenue_recognised_cents: invoice.revenue_recognised_cents,
                collected_cents: receipts
                    .iter()
                    .filter(|payment| payment.enrolment_id == enrolment.id)
                    .map(Payment::revenue_cents)
                    .sum(),
            })
        })
        .collect();

    Ok(inertia::render(
        "Academy/Batches/Show",
        props! { batch, course, students => rows, receipts },
    ))
}
