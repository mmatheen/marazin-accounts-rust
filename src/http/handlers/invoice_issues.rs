use laravel::db;
use laravel::prelude::*;

use crate::access;
use crate::actions::billing;
use crate::audit::{self, Entry};
use crate::models::{Action, Invoice, Module, User};

pub async fn store(Authenticated(user): Authenticated<User>, invoice: Invoice) -> laravel::Result<Json<Invoice>> {
    access::authorize(&user, Module::Billing, Action::Create, Some(invoice.business_unit_id)).await?;

    let invoice = db::transaction(async |_| {
        let invoice = Box::pin(billing::issue(invoice.clone())).await?;

        audit::record(
            Some(&user),
            Entry::new("invoice.issued", "invoice", invoice.id)
                .unit(invoice.business_unit_id)
                .after(&invoice),
        )
        .await?;

        Ok(invoice)
    })
    .await?;

    Ok(Json(invoice))
}
