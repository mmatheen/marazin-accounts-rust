use laravel::numeric::Decimal;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::access::{self, UnitAccess};
use crate::actions::billing::{self, InvoiceDraft, LineInput};
use crate::models::{
    Account, Action, BusinessUnit, Client, Invoice, InvoiceStatus, InvoiceType, Location, Module, Project, User,
};

#[laravel::input]
pub struct LineFields {
    #[validate(required, max_length(255))]
    pub description: String,
    pub quantity: Decimal,
    #[validate(min_value(0))]
    pub unit_price_cents: i64,
    #[validate(exists(Account::id))]
    pub account_id: Option<u64>,
}

impl LineFields {
    pub fn into_line(self) -> LineInput {
        LineInput {
            description: self.description,
            quantity: self.quantity,
            unit_price_cents: self.unit_price_cents,
            account_id: self.account_id,
        }
    }
}

#[laravel::query]
#[derive(Default)]
pub struct InvoiceFilters {
    pub business_unit_id: Option<u64>,
    pub client_id: Option<u64>,
    pub status: Option<InvoiceStatus>,
    /// Only invoices still owed: issued or partly paid.
    pub open: Option<bool>,
    pub from: Option<Date>,
    pub to: Option<Date>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewInvoice {
    #[validate(required, exists(BusinessUnit::id))]
    business_unit_id: u64,
    #[validate(required, exists(Location::id))]
    location_id: u64,
    #[validate(required, exists(Client::id))]
    client_id: u64,
    #[validate(exists(Project::id))]
    project_id: Option<u64>,
    invoice_type: InvoiceType,
    #[validate(required)]
    issued_on: Date,
    #[validate(after_or_equal(issued_on))]
    due_on: Option<Date>,
    #[serde(default)]
    #[validate(min_value(0))]
    discount_cents: i64,
    notes: Option<String>,
    #[validate(required, min_items(1), max_items(200))]
    lines: Vec<LineFields>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct EditInvoice {
    #[serde(default)]
    #[validate(min_value(0))]
    discount_cents: i64,
    #[validate(required, min_items(1), max_items(200))]
    lines: Vec<LineFields>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<InvoiceFilters>,
) -> laravel::Result<Json<Paginator<Invoice>>> {
    let units = access::units_for(&user, Module::Billing, Action::View).await?;
    laravel::abort_if(units.is_empty(), 403)?;

    let mut query = Invoice::query();
    if let UnitAccess::Only(ids) = units {
        query = query.filter(Invoice::business_unit_id.is_in(ids));
    }
    if let Some(unit) = filters.business_unit_id {
        query = query.filter(Invoice::business_unit_id.eq(unit));
    }
    if let Some(client_id) = filters.client_id {
        query = query.filter(Invoice::client_id.eq(client_id));
    }
    if let Some(status) = filters.status {
        query = query.filter(Invoice::status.eq(status));
    }
    if filters.open == Some(true) {
        query = query.filter(Invoice::status.is_in([InvoiceStatus::Issued, InvoiceStatus::PartiallyPaid]));
    }
    if let Some(from) = filters.from {
        query = query.filter(Invoice::issued_on.ge(from));
    }
    if let Some(to) = filters.to {
        query = query.filter(Invoice::issued_on.le(to));
    }

    Ok(Json(
        query
            .order_by(Invoice::issued_on.desc())
            .order_by(Invoice::id.desc())
            .paginate(50)
            .await?,
    ))
}

pub async fn show(Authenticated(user): Authenticated<User>, mut invoice: Invoice) -> laravel::Result<Json<Invoice>> {
    access::authorize(&user, Module::Billing, Action::View, Some(invoice.business_unit_id)).await?;

    invoice.load((Invoice::lines, Invoice::client)).await?;

    Ok(Json(invoice))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewInvoice>,
) -> laravel::Result<(StatusCode, Json<Invoice>)> {
    access::authorize(&user, Module::Billing, Action::Create, Some(input.business_unit_id)).await?;
    ensure_client_in_unit(input.client_id, input.business_unit_id).await?;

    let mut invoice = billing::create_invoice(InvoiceDraft {
        business_unit_id: input.business_unit_id,
        location_id: input.location_id,
        client_id: input.client_id,
        project_id: input.project_id,
        invoice_type: input.invoice_type,
        issued_on: input.issued_on,
        due_on: input.due_on,
        discount_cents: input.discount_cents,
        notes: input.notes,
        lines: input.lines.into_iter().map(LineFields::into_line).collect(),
        quotation_id: None,
        recurring_invoice_id: None,
        created_by_id: Some(user.id),
    })
    .await?;

    invoice.load(Invoice::lines).await?;

    Ok((StatusCode::CREATED, Json(invoice)))
}

/// Draft invoices only; issued invoices change through credit notes.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut invoice: Invoice,
    Valid(input): Valid<EditInvoice>,
) -> laravel::Result<Json<Invoice>> {
    access::authorize(&user, Module::Billing, Action::Edit, Some(invoice.business_unit_id)).await?;

    let lines: Vec<LineInput> = input.lines.into_iter().map(LineFields::into_line).collect();
    billing::replace_lines(&mut invoice, &lines, input.discount_cents).await?;
    invoice.load(Invoice::lines).await?;

    Ok(Json(invoice))
}

pub async fn ensure_client_in_unit(client_id: u64, business_unit_id: u64) -> laravel::Result<()> {
    let client = Client::find_or_fail(client_id).await?;

    if client.business_unit_id != business_unit_id {
        laravel::validation::invalid!(client_id => "The client belongs to another unit.");
    }

    Ok(())
}
