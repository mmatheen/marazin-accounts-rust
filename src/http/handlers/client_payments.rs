use laravel::db;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::civil::Date;

use super::invoices::ensure_client_in_unit;
use crate::access::{self, UnitAccess};
use crate::actions::billing::{self, Allocation, PaymentInput};
use crate::audit::{self, Entry};
use crate::models::{Account, Action, BusinessUnit, Client, ClientPayment, Invoice, Location, Module, User};

#[laravel::query]
#[derive(Default)]
pub struct PaymentFilters {
    pub business_unit_id: Option<u64>,
    pub client_id: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewPayment {
    #[validate(required, exists(BusinessUnit::id))]
    business_unit_id: u64,
    #[validate(required, exists(Location::id))]
    location_id: u64,
    #[validate(required, exists(Client::id))]
    client_id: u64,
    #[validate(required, exists(Account::id))]
    account_id: u64,
    #[validate(required)]
    received_on: Date,
    #[validate(required, min_value(1))]
    amount_cents: i64,
    #[validate(required, one_of("cash", "bank_transfer", "card", "cheque", "online"))]
    method: String,
    #[validate(max_length(255))]
    reference: Option<String>,
    #[serde(default)]
    #[validate(max_items(100))]
    allocations: Vec<AllocationFields>,
}

#[laravel::input]
pub struct AllocationFields {
    #[validate(required, exists(Invoice::id))]
    invoice_id: u64,
    #[validate(required, min_value(1))]
    amount_cents: i64,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<PaymentFilters>,
) -> laravel::Result<Json<Paginator<ClientPayment>>> {
    let units = access::units_for(&user, Module::Billing, Action::View).await?;
    laravel::abort_if(units.is_empty(), 403)?;

    let mut query = ClientPayment::query();
    if let UnitAccess::Only(ids) = units {
        query = query.filter(ClientPayment::business_unit_id.is_in(ids));
    }
    if let Some(unit) = filters.business_unit_id {
        query = query.filter(ClientPayment::business_unit_id.eq(unit));
    }
    if let Some(client_id) = filters.client_id {
        query = query.filter(ClientPayment::client_id.eq(client_id));
    }

    Ok(Json(
        query
            .order_by(ClientPayment::received_on.desc())
            .order_by(ClientPayment::id.desc())
            .paginate(50)
            .await?,
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewPayment>,
) -> laravel::Result<(StatusCode, Json<ClientPayment>)> {
    access::authorize(&user, Module::Billing, Action::Create, Some(input.business_unit_id)).await?;
    ensure_client_in_unit(input.client_id, input.business_unit_id).await?;

    let payment = db::transaction(async |_| {
        let payment = Box::pin(billing::receive(PaymentInput {
            business_unit_id: input.business_unit_id,
            location_id: input.location_id,
            client_id: input.client_id,
            account_id: input.account_id,
            received_on: input.received_on,
            amount_cents: input.amount_cents,
            method: input.method.clone(),
            reference: input.reference.clone(),
            allocations: input
                .allocations
                .iter()
                .map(|allocation| Allocation {
                    invoice_id: allocation.invoice_id,
                    amount_cents: allocation.amount_cents,
                })
                .collect(),
            created_by_id: Some(user.id),
        }))
        .await?;

        audit::record(
            Some(&user),
            Entry::new("client_payment.received", "client_payment", payment.id)
                .unit(payment.business_unit_id)
                .after(&payment),
        )
        .await?;

        Ok(payment)
    })
    .await?;

    Ok((StatusCode::CREATED, Json(payment)))
}
