use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;

use super::authorize_any;
use crate::audit::{self, Entry};
use crate::models::payroll::BankFileTemplate;
use crate::models::{Action, Module, User};

/// A bank's layout: `row` uses `{name}`, `{account_number}`, `{bank_code}`, `{branch_code}`, `{amount}`,
/// `{amount_cents}`, `{reference}`, `{employee_no}`, `{pay_date}` and `{pay_date_compact}`; the header and footer may
/// also use `{count}`, `{total}` and `{total_cents}`.
#[laravel::input(fills = BankFileTemplate)]
#[validate(authenticated)]
pub struct NewTemplate {
    #[validate(required, max_length(255), unique(BankFileTemplate::name))]
    pub name: String,
    #[validate(alpha_num, max_length(8))]
    pub file_extension: Sometimes<String>,
    pub header: Option<String>,
    #[validate(required, max_length(2000))]
    pub row: String,
    pub footer: Option<String>,
}

#[laravel::input(fills = BankFileTemplate)]
#[validate(authenticated)]
pub struct EditTemplate {
    #[validate(alpha_num, max_length(8))]
    pub file_extension: Sometimes<String>,
    pub header: Sometimes<Option<String>>,
    #[validate(required, max_length(2000))]
    pub row: Sometimes<String>,
    pub footer: Sometimes<Option<String>>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<BankFileTemplate>>> {
    authorize_any(&user, Module::Payroll, Action::View).await?;
    Ok(Json(
        BankFileTemplate::query()
            .order_by(BankFileTemplate::id.asc())
            .get()
            .await?,
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewTemplate>,
) -> laravel::Result<Created<BankFileTemplate>> {
    authorize_any(&user, Module::Settings, Action::Edit).await?;
    let template = create!(BankFileTemplate { ..input }).await?;
    audit::record(
        Some(&user),
        Entry::new("bank_file_template.created", "bank_file_template", template.id).after(&template),
    )
    .await?;
    Ok(Created(template))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut bank_file_template: BankFileTemplate,
    Valid(input): Valid<EditTemplate>,
) -> laravel::Result<Json<BankFileTemplate>> {
    authorize_any(&user, Module::Settings, Action::Edit).await?;
    let before = bank_file_template.clone();
    update!(bank_file_template { ..input }).await?;
    audit::record(
        Some(&user),
        Entry::new(
            "bank_file_template.updated",
            "bank_file_template",
            bank_file_template.id,
        )
        .before(&before)
        .after(&bank_file_template),
    )
    .await?;
    Ok(Json(bank_file_template))
}
