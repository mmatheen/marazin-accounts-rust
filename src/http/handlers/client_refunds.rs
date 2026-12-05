use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::access;
use crate::actions::billing;
use crate::models::{Account, Action, ClientRefund, Invoice, Module, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewRefund {
    #[validate(required, exists(Account::id))]
    account_id: u64,
    #[validate(required, min_value(1))]
    amount_cents: i64,
    #[validate(required)]
    paid_on: Date,
    #[validate(required, max_length(2000))]
    reason: String,
}

/// Requests a refund of the client's credit on an invoice; it is paid once approved.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    invoice: Invoice,
    Valid(input): Valid<NewRefund>,
) -> laravel::Result<(StatusCode, Json<ClientRefund>)> {
    access::authorize(&user, Module::Billing, Action::Create, Some(invoice.business_unit_id)).await?;

    let refund = Box::pin(billing::request_refund(
        &user,
        &invoice,
        input.account_id,
        input.amount_cents,
        input.paid_on,
        &input.reason,
    ))
    .await?;

    let refund = refund.fresh().await?.or_abort(404)?;

    Ok((StatusCode::CREATED, Json(refund)))
}
