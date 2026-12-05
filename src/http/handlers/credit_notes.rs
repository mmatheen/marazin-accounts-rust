use laravel::db;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::access;
use crate::actions::billing;
use crate::audit::{self, Entry};
use crate::models::{Action, CreditNote, Invoice, Module, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewCreditNote {
    #[validate(required, min_value(1))]
    amount_cents: i64,
    #[validate(required)]
    issued_on: Date,
    #[validate(required, max_length(2000))]
    reason: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    invoice: Invoice,
    Valid(input): Valid<NewCreditNote>,
) -> laravel::Result<(StatusCode, Json<CreditNote>)> {
    access::authorize(&user, Module::Billing, Action::Create, Some(invoice.business_unit_id)).await?;

    let note = db::transaction(async |_| {
        let note = Box::pin(billing::credit(
            invoice.clone(),
            input.amount_cents,
            input.issued_on,
            &input.reason,
            Some(user.id),
        ))
        .await?;

        audit::record(
            Some(&user),
            Entry::new("credit_note.issued", "credit_note", note.id)
                .unit(invoice.business_unit_id)
                .after(&note),
        )
        .await?;

        Ok(note)
    })
    .await?;

    Ok((StatusCode::CREATED, Json(note)))
}
