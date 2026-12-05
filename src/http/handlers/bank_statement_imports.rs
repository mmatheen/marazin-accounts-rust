use laravel::http::UploadedFile;
use laravel::prelude::*;

use crate::access;
use crate::actions::banking;
use crate::models::{Action, BankStatementImport, Module, MoneyAccount, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewImport {
    #[validate(required, extensions("csv", "xlsx", "xls"), max_kilobytes(5120))]
    statement: UploadedFile,
}

/// Imports a CSV or Excel statement and matches its lines to the books and bank rules.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    money_account: MoneyAccount,
    Valid(input): Valid<NewImport>,
) -> laravel::Result<(StatusCode, Json<BankStatementImport>)> {
    access::authorize(
        &user,
        Module::Banking,
        Action::Create,
        Some(money_account.business_unit_id),
    )
    .await?;

    let file_name = input.statement.client_name().to_string();
    let rows = banking::read_rows(&file_name, input.statement.bytes().await?)?;
    let lines = banking::parse_rows(&rows)?;
    let import = Box::pin(banking::import_statement(
        &money_account,
        &file_name,
        lines,
        Some(user.id),
    ))
    .await?;

    Ok((StatusCode::CREATED, Json(import)))
}
