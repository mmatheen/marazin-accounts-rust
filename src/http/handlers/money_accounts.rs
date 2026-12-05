use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::access::{self, UnitAccess};
use crate::actions::banking::{self, NewMoneyAccount};
use crate::audit::{self, Entry};
use crate::models::{Action, BusinessUnit, Module, MoneyAccount, MoneyAccountKind, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewAccount {
    #[validate(required, exists(BusinessUnit::id))]
    business_unit_id: u64,
    kind: MoneyAccountKind,
    #[validate(required, max_length(100))]
    name: String,
    #[validate(max_length(100))]
    bank_name: Option<String>,
    #[validate(max_length(50))]
    account_number: Option<String>,
    #[serde(default = "lkr")]
    #[validate(min_length(3), max_length(3))]
    currency: String,
    #[serde(default)]
    #[validate(min_value(0))]
    float_cents: i64,
    #[validate(exists(User::id))]
    custodian_id: Option<u64>,
}

fn lkr() -> String {
    "LKR".into()
}

#[laravel::input(fills = MoneyAccount)]
#[validate(authenticated)]
pub struct EditAccount {
    #[validate(required, max_length(100))]
    name: Sometimes<String>,
    bank_name: Sometimes<Option<String>>,
    account_number: Sometimes<Option<String>>,
    #[validate(min_value(0))]
    float_cents: Sometimes<i64>,
    #[validate(exists(User::id))]
    custodian_id: Sometimes<Option<u64>>,
    is_active: Sometimes<bool>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<MoneyAccount>>> {
    let units = access::units_for(&user, Module::Banking, Action::View).await?;
    laravel::abort_if(units.is_empty(), 403)?;

    let mut query = MoneyAccount::query()
        .order_by(MoneyAccount::business_unit_id)
        .order_by(MoneyAccount::name);
    if let UnitAccess::Only(ids) = units {
        query = query.filter(MoneyAccount::business_unit_id.is_in(ids));
    }

    Ok(Json(query.get().await?))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    mut money_account: MoneyAccount,
) -> laravel::Result<Json<MoneyAccount>> {
    access::authorize(
        &user,
        Module::Banking,
        Action::View,
        Some(money_account.business_unit_id),
    )
    .await?;

    money_account.load(MoneyAccount::account).await?;

    Ok(Json(money_account))
}

/// Opening an account adds a ledger account to the chart, so it needs Banking approve rights.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewAccount>,
) -> laravel::Result<(StatusCode, Json<MoneyAccount>)> {
    access::authorize(&user, Module::Banking, Action::Approve, Some(input.business_unit_id)).await?;

    let money_account = Box::pin(banking::open_account(NewMoneyAccount {
        business_unit_id: input.business_unit_id,
        kind: input.kind,
        name: input.name,
        bank_name: input.bank_name,
        account_number: input.account_number,
        currency: input.currency,
        float_cents: input.float_cents,
        custodian_id: input.custodian_id,
    }))
    .await?;

    audit::record(
        Some(&user),
        Entry::new("money_account.opened", "money_account", money_account.id)
            .unit(money_account.business_unit_id)
            .after(&money_account),
    )
    .await?;

    Ok((StatusCode::CREATED, Json(money_account)))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut money_account: MoneyAccount,
    Valid(input): Valid<EditAccount>,
) -> laravel::Result<Json<MoneyAccount>> {
    access::authorize(
        &user,
        Module::Banking,
        Action::Approve,
        Some(money_account.business_unit_id),
    )
    .await?;

    let before = money_account.clone();
    update!(money_account { ..input }).await?;
    audit::record(
        Some(&user),
        Entry::new("money_account.updated", "money_account", money_account.id)
            .unit(money_account.business_unit_id)
            .before(&before)
            .after(&money_account),
    )
    .await?;

    Ok(Json(money_account))
}
