use laravel::db::Json as JsonColumn;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::Sometimes;

use super::invoices::ensure_client_in_unit;
use crate::access::{self, UnitAccess};
use crate::models::{
    Account, Action, BusinessUnit, Client, Frequency, Location, Module, Project, RecurringInvoice, TemplateLine, User,
};

#[laravel::input]
pub struct TemplateLineFields {
    #[validate(required, max_length(255))]
    description: String,
    quantity: Decimal,
    #[validate(min_value(0))]
    unit_price_cents: i64,
    #[validate(exists(Account::id))]
    account_id: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewSchedule {
    #[validate(required, exists(BusinessUnit::id))]
    business_unit_id: u64,
    #[validate(required, exists(Location::id))]
    location_id: u64,
    #[validate(required, exists(Client::id))]
    client_id: u64,
    #[validate(exists(Project::id))]
    project_id: Option<u64>,
    #[validate(required, max_length(255))]
    name: String,
    frequency: Frequency,
    #[validate(required)]
    next_run_on: Date,
    #[validate(after_or_equal(next_run_on))]
    ends_on: Option<Date>,
    #[serde(default)]
    auto_issue: bool,
    #[validate(required, min_items(1), max_items(50))]
    lines: Vec<TemplateLineFields>,
}

#[laravel::input(fills = RecurringInvoice)]
#[validate(authenticated)]
pub struct EditSchedule {
    #[validate(required, max_length(255))]
    name: Sometimes<String>,
    next_run_on: Sometimes<Date>,
    ends_on: Sometimes<Option<Date>>,
    auto_issue: Sometimes<bool>,
    is_active: Sometimes<bool>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<RecurringInvoice>>> {
    let units = access::units_for(&user, Module::Billing, Action::View).await?;
    laravel::abort_if(units.is_empty(), 403)?;

    let mut query = RecurringInvoice::query().order_by(RecurringInvoice::next_run_on);
    if let UnitAccess::Only(ids) = units {
        query = query.filter(RecurringInvoice::business_unit_id.is_in(ids));
    }

    Ok(Json(query.get().await?))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewSchedule>,
) -> laravel::Result<(StatusCode, Json<RecurringInvoice>)> {
    access::authorize(&user, Module::Billing, Action::Create, Some(input.business_unit_id)).await?;
    ensure_client_in_unit(input.client_id, input.business_unit_id).await?;

    let lines = JsonColumn(
        input
            .lines
            .into_iter()
            .map(|line| TemplateLine {
                description: line.description,
                quantity: line.quantity,
                unit_price_cents: line.unit_price_cents,
                account_id: line.account_id,
            })
            .collect::<Vec<_>>(),
    );

    let schedule = create!(RecurringInvoice {
        business_unit_id: input.business_unit_id,
        location_id: input.location_id,
        client_id: input.client_id,
        project_id: input.project_id,
        name: input.name,
        frequency: input.frequency,
        next_run_on: input.next_run_on,
        ends_on: input.ends_on,
        auto_issue: input.auto_issue,
        lines,
    })
    .await?;

    Ok((StatusCode::CREATED, Json(schedule)))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut recurring_invoice: RecurringInvoice,
    Valid(input): Valid<EditSchedule>,
) -> laravel::Result<Json<RecurringInvoice>> {
    access::authorize(
        &user,
        Module::Billing,
        Action::Edit,
        Some(recurring_invoice.business_unit_id),
    )
    .await?;

    update!(recurring_invoice { ..input }).await?;

    Ok(Json(recurring_invoice))
}
