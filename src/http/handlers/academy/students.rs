use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde::Serialize;

use super::authorize;
use crate::actions::academy::enrolments::Billing;
use crate::actions::academy::{numbering, payments};
use crate::models::academy::{Enrolment, Student};
use crate::models::{Action, User};

#[laravel::query]
#[derive(Default)]
pub struct StudentFilters {
    pub search: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewStudent {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(starts_with("+"), max_length(20))]
    pub phone: Option<String>,
    #[validate(email)]
    pub email: Option<String>,
    #[validate(max_length(20))]
    pub nic: Option<String>,
    #[serde(default)]
    pub email_receipts: bool,
    #[validate(max_length(100))]
    pub ims_id: Option<String>,
}

#[laravel::input(fills = Student)]
#[validate(authenticated)]
pub struct EditStudent {
    #[validate(required, max_length(255))]
    name: Sometimes<String>,
    #[validate(starts_with("+"), max_length(20))]
    phone: Sometimes<Option<String>>,
    #[validate(email)]
    email: Sometimes<Option<String>>,
    #[validate(max_length(20))]
    nic: Sometimes<Option<String>>,
    email_receipts: Sometimes<bool>,
}

#[derive(Serialize)]
pub struct StudentAccount {
    student: Student,
    credit_cents: i64,
    enrolments: Vec<EnrolmentBalance>,
}

#[derive(Serialize)]
pub struct EnrolmentBalance {
    enrolment: Enrolment,
    invoice_number: String,
    balance_cents: i64,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<StudentFilters>,
) -> laravel::Result<Json<Paginator<Student>>> {
    authorize(&user, Action::View).await?;

    let mut query = Student::query();

    if let Some(search) = filters.search.filter(|search| !search.is_empty()) {
        query = query.filter(
            Student::name.contains(&search) | Student::student_no.contains(&search) | Student::phone.contains(&search),
        );
    }

    Ok(Json(query.order_by(Student::id.desc()).paginate(50).await?))
}

/// The student's account: credit held and what they owe on each enrolment, including balances
/// flagged uncollectable after a dropout.
pub async fn show(Authenticated(user): Authenticated<User>, student: Student) -> laravel::Result<Json<StudentAccount>> {
    authorize(&user, Action::View).await?;

    let mut enrolments = Vec::new();

    for enrolment in Enrolment::query()
        .filter(Enrolment::student_id.eq(student.id))
        .order_by(Enrolment::id.asc())
        .get()
        .await?
    {
        let billing = Billing::load(enrolment.id).await?;

        enrolments.push(EnrolmentBalance {
            balance_cents: payments::balance_cents(&billing).await? + enrolment.uncollectable_cents,
            invoice_number: billing.invoice.number,
            enrolment,
        });
    }

    Ok(Json(StudentAccount {
        credit_cents: student.credit_balance().await?,
        student,
        enrolments,
    }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewStudent>,
) -> laravel::Result<(StatusCode, Json<Student>)> {
    authorize(&user, Action::Create).await?;

    Ok((StatusCode::CREATED, Json(create_student(input).await?)))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut student: Student,
    Valid(input): Valid<EditStudent>,
) -> laravel::Result<Json<Student>> {
    authorize(&user, Action::Edit).await?;

    update!(student { ..input }).await?;

    Ok(Json(student))
}

pub async fn create_student(input: NewStudent) -> laravel::Result<Student> {
    create!(Student {
        student_no: numbering::next(numbering::STUDENT).await?,
        name: input.name,
        phone: input.phone,
        email: input.email,
        nic: input.nic,
        email_receipts: input.email_receipts,
        ims_id: input.ims_id,
    })
    .await
}
