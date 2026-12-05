use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::access::{self, UnitAccess};
use crate::models::{Action, BusinessUnit, Client, Module, User};

#[laravel::input(fills = Client)]
#[validate(authenticated)]
pub struct NewClient {
    #[validate(required, exists(BusinessUnit::id))]
    business_unit_id: u64,
    #[validate(required, max_length(255))]
    name: String,
    #[validate(email)]
    email: Option<String>,
    #[validate(max_length(50))]
    phone: Option<String>,
    address: Option<String>,
    #[validate(min_value(0), max_value(365))]
    credit_days: Sometimes<i32>,
}

#[laravel::input(fills = Client)]
#[validate(authenticated)]
pub struct EditClient {
    #[validate(required, max_length(255))]
    name: Sometimes<String>,
    #[validate(email)]
    email: Sometimes<Option<String>>,
    phone: Sometimes<Option<String>>,
    address: Sometimes<Option<String>>,
    #[validate(min_value(0), max_value(365))]
    credit_days: Sometimes<i32>,
    is_active: Sometimes<bool>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<Client>>> {
    let units = access::units_for(&user, Module::Billing, Action::View).await?;
    laravel::abort_if(units.is_empty(), 403)?;

    let mut query = Client::query().order_by(Client::name);
    if let UnitAccess::Only(ids) = units {
        query = query.filter(Client::business_unit_id.is_in(ids));
    }

    Ok(Json(query.get().await?))
}

pub async fn show(Authenticated(user): Authenticated<User>, mut client: Client) -> laravel::Result<Json<Client>> {
    access::authorize(&user, Module::Billing, Action::View, Some(client.business_unit_id)).await?;

    client.load(Client::contacts).await?;

    Ok(Json(client))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewClient>,
) -> laravel::Result<(StatusCode, Json<Client>)> {
    access::authorize(&user, Module::Billing, Action::Create, Some(input.business_unit_id)).await?;

    let client = create!(Client { ..input }).await?;

    Ok((StatusCode::CREATED, Json(client)))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut client: Client,
    Valid(input): Valid<EditClient>,
) -> laravel::Result<Json<Client>> {
    access::authorize(&user, Module::Billing, Action::Edit, Some(client.business_unit_id)).await?;

    update!(client { ..input }).await?;

    Ok(Json(client))
}
