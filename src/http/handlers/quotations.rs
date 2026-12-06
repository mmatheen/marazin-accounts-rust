use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::civil::Date;

use super::invoices::{LineFields, ensure_client_in_unit};
use crate::access::{self, UnitAccess};
use crate::actions::billing::{self, QuotationDraft};
use crate::models::{Action, BusinessUnit, Client, Module, Quotation, User};

#[laravel::query]
#[derive(Default)]
pub struct QuotationFilters {
    pub business_unit_id: Option<u64>,
    pub client_id: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewQuotation {
    #[validate(required, exists(BusinessUnit::id))]
    business_unit_id: u64,
    #[validate(required, exists(Client::id))]
    client_id: u64,
    #[validate(required)]
    issued_on: Date,
    #[validate(after_or_equal(issued_on))]
    valid_until: Option<Date>,
    #[validate(max_length(255))]
    project_name: Option<String>,
    notes: Option<String>,
    #[serde(default)]
    #[validate(min_value(0))]
    discount_cents: i64,
    #[validate(required, min_items(1), max_items(200))]
    lines: Vec<LineFields>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<QuotationFilters>,
) -> laravel::Result<Json<Paginator<Quotation>>> {
    let units = access::units_for(&user, Module::Billing, Action::View).await?;
    laravel::abort_if(units.is_empty(), 403)?;

    let mut query = Quotation::query();
    if let UnitAccess::Only(ids) = units {
        query = query.filter(Quotation::business_unit_id.is_in(ids));
    }
    if let Some(unit) = filters.business_unit_id {
        query = query.filter(Quotation::business_unit_id.eq(unit));
    }
    if let Some(client_id) = filters.client_id {
        query = query.filter(Quotation::client_id.eq(client_id));
    }

    Ok(Json(query.order_by(Quotation::id.desc()).paginate(50).await?))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    mut quotation: Quotation,
) -> laravel::Result<Json<Quotation>> {
    access::authorize(&user, Module::Billing, Action::View, Some(quotation.business_unit_id)).await?;

    quotation.load((Quotation::lines, Quotation::client)).await?;

    Ok(Json(quotation))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewQuotation>,
) -> laravel::Result<(StatusCode, Json<Quotation>)> {
    access::authorize(&user, Module::Billing, Action::Create, Some(input.business_unit_id)).await?;
    ensure_client_in_unit(input.client_id, input.business_unit_id).await?;

    let mut quotation = billing::create_quotation(QuotationDraft {
        business_unit_id: input.business_unit_id,
        client_id: input.client_id,
        issued_on: input.issued_on,
        valid_until: input.valid_until,
        project_name: input.project_name,
        notes: input.notes,
        discount_cents: input.discount_cents,
        lines: input.lines.into_iter().map(LineFields::into_line).collect(),
        created_by_id: Some(user.id),
    })
    .await?;

    quotation.load(Quotation::lines).await?;

    Ok((StatusCode::CREATED, Json(quotation)))
}
