use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::access;
use crate::actions::billing::{self, Statement};
use crate::models::{Action, Client, Module, User};

#[laravel::query]
#[derive(Default)]
pub struct StatementPeriod {
    from: Option<Date>,
    to: Option<Date>,
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    client: Client,
    Query(period): Query<StatementPeriod>,
) -> laravel::Result<Json<Statement>> {
    access::authorize(&user, Module::Billing, Action::View, Some(client.business_unit_id)).await?;

    let to = match period.to {
        Some(to) => to,
        None => laravel::now().in_tz("Asia/Colombo")?.date(),
    };
    let from = period.from.unwrap_or_else(|| to.first_of_month());

    Ok(Json(billing::statement(client, from, to).await?))
}
