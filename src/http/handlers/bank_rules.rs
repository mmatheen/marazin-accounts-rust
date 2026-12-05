use laravel::model::create;
use laravel::prelude::*;

use crate::access;
use crate::models::{Account, Action, BankRule, CostCentre, Module, MoneyAccount, RuleDirection, User};

#[laravel::input(fills = BankRule)]
#[validate(authenticated)]
pub struct NewRule {
    #[validate(exists(MoneyAccount::id))]
    money_account_id: Option<u64>,
    #[validate(required, min_length(2), max_length(100))]
    contains: String,
    direction: RuleDirection,
    #[validate(required, exists(Account::id))]
    account_id: u64,
    #[validate(exists(CostCentre::id))]
    cost_centre_id: Option<u64>,
    #[validate(max_length(255))]
    description: Option<String>,
    #[serde(default = "default_priority")]
    priority: i32,
}

fn default_priority() -> i32 {
    100
}

/// Rules are shared across units, like the chart; any banking edit permission manages them.
async fn authorize(user: &User, action: Action) -> laravel::Result<()> {
    let units = access::units_for(user, Module::Banking, action).await?;
    laravel::abort_if(units.is_empty(), 403)
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<BankRule>>> {
    authorize(&user, Action::View).await?;

    Ok(Json(
        BankRule::query()
            .order_by(BankRule::priority)
            .order_by(BankRule::id)
            .get()
            .await?,
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewRule>,
) -> laravel::Result<(StatusCode, Json<BankRule>)> {
    authorize(&user, Action::Edit).await?;

    Ok((StatusCode::CREATED, Json(create!(BankRule { ..input }).await?)))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, bank_rule: BankRule) -> laravel::Result<StatusCode> {
    authorize(&user, Action::Delete).await?;

    bank_rule.delete().await?;

    Ok(StatusCode::NO_CONTENT)
}
