use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::access;
use crate::actions::billing;
use crate::models::{Action, Invoice, Location, Module, Quotation, User};

#[laravel::input]
#[validate(authenticated)]
pub struct Conversion {
    #[validate(required, exists(Location::id))]
    location_id: u64,
    #[validate(required)]
    issued_on: Date,
}

/// Turns an approved quotation into a draft invoice (and its project, when it names one).
pub async fn store(
    Authenticated(user): Authenticated<User>,
    quotation: Quotation,
    Valid(input): Valid<Conversion>,
) -> laravel::Result<(StatusCode, Json<Invoice>)> {
    access::authorize(&user, Module::Billing, Action::Create, Some(quotation.business_unit_id)).await?;

    let mut invoice = Box::pin(billing::convert(
        quotation,
        input.location_id,
        input.issued_on,
        Some(user.id),
    ))
    .await?;
    invoice.load(Invoice::lines).await?;

    Ok((StatusCode::CREATED, Json(invoice)))
}
