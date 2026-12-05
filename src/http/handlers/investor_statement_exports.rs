use laravel::http::Download;
use laravel::prelude::*;

use crate::models::{InvestorAgreement, InvestorAgreementPolicy, InvestorStatement, User};
use crate::reports::investor_statement;
use crate::support::reports::Format;

#[laravel::query]
pub struct ExportOptions {
    #[default]
    pub format: Format,
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    statement: InvestorStatement,
    Query(options): Query<ExportOptions>,
) -> laravel::Result<Download> {
    let agreement = InvestorAgreement::find_or_fail(statement.investor_agreement_id).await?;
    user.authorize(InvestorAgreementPolicy::view, &agreement).await?;

    let report = investor_statement::build(&statement).await?;
    let name = format!(
        "investor-statement-{}-{}",
        agreement.reference,
        statement.period.strftime("%Y-%m")
    );

    report.download(&name, options.format)
}
