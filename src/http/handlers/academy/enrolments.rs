use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use super::authorize;
use crate::actions::academy::enrolments::{self, Billing, NewEnrolment};
use crate::actions::academy::payments as payment_actions;
use crate::models::academy::{
    Batch, Discount, Enrolment, EnrolmentStatus, Installment, Invoice, Payment, PlanStep, Refund, SalesAgent, Student,
};
use crate::models::{Action, User};

#[laravel::query]
#[derive(Default)]
pub struct EnrolmentFilters {
    pub batch_id: Option<u64>,
    pub student_id: Option<u64>,
    pub status: Option<EnrolmentStatus>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct EnrolStudent {
    #[validate(required, exists(Student::id))]
    student_id: u64,
    #[validate(required, exists(Batch::id))]
    batch_id: u64,
    #[validate(exists(SalesAgent::id))]
    sales_agent_id: Option<u64>,
    #[validate(required)]
    enrolled_on: Date,
    /// A plan agreed with this student; the course's default plan when left out.
    #[validate(min_items(1), max_items(36))]
    plan: Option<Vec<PlanStep>>,
}

/// An enrolment's invoice with its printed instalment schedule, and everything paid or adjusted.
#[derive(Serialize)]
pub struct EnrolmentAccount {
    pub enrolment: Enrolment,
    pub invoice: Invoice,
    pub installments: Vec<Installment>,
    pub payments: Vec<Payment>,
    pub discounts: Vec<Discount>,
    pub refunds: Vec<Refund>,
    pub balance_cents: i64,
}

impl EnrolmentAccount {
    pub async fn load(enrolment_id: u64) -> laravel::Result<Self> {
        let billing = Billing::load(enrolment_id).await?;

        Ok(Self {
            installments: billing.installments().await?,
            payments: Payment::query()
                .filter(Payment::enrolment_id.eq(enrolment_id))
                .order_by(Payment::id.asc())
                .get()
                .await?,
            discounts: Discount::query()
                .filter(Discount::enrolment_id.eq(enrolment_id))
                .order_by(Discount::id.asc())
                .get()
                .await?,
            refunds: Refund::query()
                .filter(Refund::enrolment_id.eq(enrolment_id))
                .order_by(Refund::id.asc())
                .get()
                .await?,
            balance_cents: payment_actions::balance_cents(&billing).await?,
            enrolment: billing.enrolment,
            invoice: billing.invoice,
        })
    }
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<EnrolmentFilters>,
) -> laravel::Result<Json<Paginator<Enrolment>>> {
    authorize(&user, Action::View).await?;

    let mut query = Enrolment::query();

    if let Some(batch) = filters.batch_id {
        query = query.filter(Enrolment::batch_id.eq(batch));
    }
    if let Some(student) = filters.student_id {
        query = query.filter(Enrolment::student_id.eq(student));
    }
    if let Some(status) = filters.status {
        query = query.filter(Enrolment::status.eq(status));
    }

    Ok(Json(query.order_by(Enrolment::id.desc()).paginate(50).await?))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    enrolment: Enrolment,
) -> laravel::Result<Json<EnrolmentAccount>> {
    authorize(&user, Action::View).await?;

    Ok(Json(EnrolmentAccount::load(enrolment.id).await?))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<EnrolStudent>,
) -> laravel::Result<(StatusCode, Json<EnrolmentAccount>)> {
    authorize(&user, Action::Create).await?;

    let billing = enrolments::enrol(
        &user,
        NewEnrolment {
            student_id: input.student_id,
            batch_id: input.batch_id,
            sales_agent_id: input.sales_agent_id,
            enrolled_on: input.enrolled_on,
            plan: input.plan,
            transferred_from_id: None,
        },
    )
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(EnrolmentAccount::load(billing.enrolment.id).await?),
    ))
}
