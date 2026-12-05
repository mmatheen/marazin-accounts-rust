use laravel::db;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::access;
use crate::actions::billing;
use crate::audit::{self, Entry};
use crate::models::{Action, Invoice, Module, User};

#[laravel::input]
#[validate(authenticated)]
pub struct VoidInput {
    #[validate(required)]
    voided_on: Date,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    invoice: Invoice,
    Valid(input): Valid<VoidInput>,
) -> laravel::Result<Json<Invoice>> {
    access::authorize(&user, Module::Billing, Action::Delete, Some(invoice.business_unit_id)).await?;

    let voided = db::transaction(async |_| {
        let voided = Box::pin(billing::void(invoice.clone(), input.voided_on)).await?;

        audit::record(
            Some(&user),
            Entry::new("invoice.voided", "invoice", invoice.id)
                .unit(invoice.business_unit_id)
                .before(&invoice)
                .after(&voided),
        )
        .await?;

        Ok(voided)
    })
    .await?;

    Ok(Json(voided))
}
