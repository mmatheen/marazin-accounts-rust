use laravel::http::Download;
use laravel::prelude::*;

use crate::access;
use crate::actions::payroll::outputs;
use crate::models::payroll::{BankFileTemplate, PayrollRun};
use crate::models::{Action, Module, User};

#[laravel::query]
#[derive(Default)]
pub struct BankFileQuery {
    pub template: Option<u64>,
}

/// The bulk salary transfer file for a locked run, in the chosen bank's template (the first template by default).
/// Staff without a bank account are named in the `x-missing-accounts` header.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    payroll_run: PayrollRun,
    Query(query): Query<BankFileQuery>,
) -> laravel::Result<Response> {
    access::authorize(
        &user,
        Module::Payroll,
        Action::Export,
        Some(payroll_run.business_unit_id),
    )
    .await?;
    outputs::ensure_locked(&payroll_run)?;

    let template = match query.template {
        Some(id) => BankFileTemplate::find_or_fail(id).await?,
        None => {
            BankFileTemplate::query()
                .order_by(BankFileTemplate::id.asc())
                .first_or_fail()
                .await?
        }
    };
    let (file, missing) = outputs::bank_file(&payroll_run, &template).await?;
    let name = format!(
        "salary-transfer-{}.{}",
        payroll_run.reference(),
        template.file_extension
    );

    Ok(Download::new(name, file)
        .into_response()
        .with_header("x-missing-accounts", missing.join("; ")))
}
