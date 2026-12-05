use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::access;
use crate::models::{Action, Module, User, Vendor};

#[laravel::input(fills = Vendor)]
#[validate(authenticated)]
pub struct NewVendor {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(email)]
    email: Option<String>,
    #[validate(max_length(50))]
    phone: Option<String>,
    address: Option<String>,
    #[validate(min_value(0), max_value(365))]
    credit_days: Sometimes<i32>,
    #[validate(min_length(3), max_length(3))]
    currency: Sometimes<String>,
}

#[laravel::input(fills = Vendor)]
#[validate(authenticated)]
pub struct EditVendor {
    #[validate(required, max_length(255))]
    name: Sometimes<String>,
    #[validate(email)]
    email: Sometimes<Option<String>>,
    phone: Sometimes<Option<String>>,
    address: Sometimes<Option<String>>,
    #[validate(min_value(0), max_value(365))]
    credit_days: Sometimes<i32>,
    #[validate(min_length(3), max_length(3))]
    currency: Sometimes<String>,
    is_active: Sometimes<bool>,
}

/// Vendors are shared by both units, so any purchases permission in any unit is enough.
async fn authorize_any_unit(user: &User, action: Action) -> laravel::Result<()> {
    let units = access::units_for(user, Module::Purchases, action).await?;
    laravel::abort_if(units.is_empty(), 403)
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<Vendor>>> {
    authorize_any_unit(&user, Action::View).await?;

    Ok(Json(Vendor::query().order_by(Vendor::name).get().await?))
}

pub async fn show(Authenticated(user): Authenticated<User>, vendor: Vendor) -> laravel::Result<Json<Vendor>> {
    authorize_any_unit(&user, Action::View).await?;

    Ok(Json(vendor))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewVendor>,
) -> laravel::Result<(StatusCode, Json<Vendor>)> {
    authorize_any_unit(&user, Action::Create).await?;

    let vendor = create!(Vendor { ..input }).await?;

    Ok((StatusCode::CREATED, Json(vendor)))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut vendor: Vendor,
    Valid(input): Valid<EditVendor>,
) -> laravel::Result<Json<Vendor>> {
    authorize_any_unit(&user, Action::Edit).await?;

    update!(vendor { ..input }).await?;

    Ok(Json(vendor))
}
