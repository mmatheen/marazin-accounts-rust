use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::civil::Date;

use super::authorize;
use crate::actions::academy::payments::{self, NewPayment};
use crate::models::academy::{Enrolment, Payment, PaymentMethod};
use crate::models::{Action, User};

#[laravel::query]
#[derive(Default)]
pub struct PaymentFilters {
    pub enrolment_id: Option<u64>,
    pub student_id: Option<u64>,
    pub from: Option<Date>,
    pub to: Option<Date>,
    pub method: Option<PaymentMethod>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RecordPayment {
    #[validate(required, exists(Enrolment::id))]
    enrolment_id: u64,
    #[validate(required)]
    received_on: Date,
    #[validate(min_value(1))]
    amount_cents: i64,
    #[validate(not_one_of("payhere"))]
    method: PaymentMethod,
    #[validate(max_length(255))]
    reference: Option<String>,
    bank_account_id: Option<u64>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<PaymentFilters>,
) -> laravel::Result<Json<Paginator<Payment>>> {
    authorize(&user, Action::View).await?;

    let mut query = Payment::query();

    if let Some(enrolment) = filters.enrolment_id {
        query = query.filter(Payment::enrolment_id.eq(enrolment));
    }
    if let Some(student) = filters.student_id {
        query = query.filter(Payment::student_id.eq(student));
    }
    if let Some(from) = filters.from {
        query = query.filter(Payment::received_on.ge(from));
    }
    if let Some(to) = filters.to {
        query = query.filter(Payment::received_on.le(to));
    }
    if let Some(method) = filters.method {
        query = query.filter(Payment::method.eq(method));
    }

    Ok(Json(query.order_by(Payment::id.desc()).paginate(50).await?))
}

pub async fn show(Authenticated(user): Authenticated<User>, payment: Payment) -> laravel::Result<Json<Payment>> {
    authorize(&user, Action::View).await?;

    Ok(Json(payment))
}

/// Records a receipt taken onsite or by transfer, card, cheque or an instalment provider, and texts
/// the student. Online PayHere payments arrive through the PayHere notification instead.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<RecordPayment>,
) -> laravel::Result<(StatusCode, Json<Payment>)> {
    authorize(&user, Action::Create).await?;

    let payment = payments::record(
        Some(&user),
        NewPayment {
            enrolment_id: input.enrolment_id,
            received_on: input.received_on,
            amount_cents: input.amount_cents,
            method: input.method,
            reference: input.reference,
            bank_account_id: input.bank_account_id,
            payhere_payment_id: None,
        },
    )
    .await?;

    if let Err(error) = payments::send_receipt(&payment).await {
        laravel::report(error);
    }

    Ok((StatusCode::CREATED, Json(payment)))
}
