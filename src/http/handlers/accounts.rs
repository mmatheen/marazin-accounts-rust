use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::access;
use crate::audit::{self, Entry};
use crate::models::{Account, AccountType, Action, BusinessUnit, Module, User};

#[laravel::input(fills = Account)]
#[validate(authenticated)]
pub struct NewAccount {
    #[validate(required, max_length(20), unique(Account::code))]
    code: String,
    #[validate(required, max_length(255))]
    name: String,
    account_type: AccountType,
    #[validate(exists(Account::id))]
    parent_id: Option<u64>,
    #[validate(exists(BusinessUnit::id))]
    business_unit_id: Option<u64>,
    #[serde(default)]
    is_inter_unit: bool,
    description: Option<String>,
}

#[laravel::input(fills = Account)]
#[validate(authenticated)]
pub struct EditAccount {
    #[validate(required, max_length(255))]
    name: Sometimes<String>,
    is_active: Sometimes<bool>,
    description: Sometimes<Option<String>>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<Account>>> {
    authorize_view(&user).await?;

    Ok(Json(Account::query().order_by(Account::code).get().await?))
}

/// Chart of accounts changes are limited to roles that may approve ledger work (Head of Finance)...
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewAccount>,
) -> laravel::Result<(StatusCode, Json<Account>)> {
    access::authorize(&user, Module::Ledger, Action::Approve, None).await?;

    let account = laravel::db::transaction(async |_| {
        let account = create!(Account { ..&input }).await?;

        audit::record(
            Some(&user),
            Entry::new("account.created", "account", account.id).after(&account),
        )
        .await?;

        Ok(account)
    })
    .await?;

    Ok((StatusCode::CREATED, Json(account)))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut account: Account,
    Valid(input): Valid<EditAccount>,
) -> laravel::Result<Json<Account>> {
    access::authorize(&user, Module::Ledger, Action::Approve, None).await?;

    laravel::db::transaction(async |_| {
        let before = account.clone();
        update!(account { ..&input }).await?;

        audit::record(
            Some(&user),
            Entry::new("account.updated", "account", account.id)
                .before(&before)
                .after(&account),
        )
        .await
    })
    .await?;

    Ok(Json(account))
}

async fn authorize_view(user: &User) -> laravel::Result<()> {
    let units = access::units_for(user, Module::Ledger, Action::View).await?;

    laravel::abort_if(units.is_empty(), 403)
}
