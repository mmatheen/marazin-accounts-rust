use laravel::http::Created;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::investor_statements;
use crate::audit::{self, Entry};
use crate::models::{InvestorAgreement, InvestorAgreementPolicy, InvestorStatement, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StatementMonth {
    /// Any date in the month; statements are keyed by the first of the month.
    #[validate(required)]
    period: Date,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    agreement: InvestorAgreement,
) -> laravel::Result<Json<Vec<InvestorStatement>>> {
    user.authorize(InvestorAgreementPolicy::view, &agreement).await?;

    Ok(Json(
        agreement.statements().order_by(InvestorStatement::period).get().await?,
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    agreement: InvestorAgreement,
    Valid(input): Valid<StatementMonth>,
) -> laravel::Result<Created<InvestorStatement>> {
    user.authorize(InvestorAgreementPolicy::edit, &agreement).await?;

    let statement = investor_statements::generate(&agreement, input.period).await?;
    audit::record(
        Some(&user),
        Entry::new("investor_statement.generated", "investor_statement", statement.id)
            .unit(agreement.business_unit_id)
            .after(&statement),
    )
    .await?;

    Ok(Created(statement))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    statement: InvestorStatement,
) -> laravel::Result<Json<InvestorStatement>> {
    let agreement = InvestorAgreement::find_or_fail(statement.investor_agreement_id).await?;
    user.authorize(InvestorAgreementPolicy::view, &agreement).await?;

    Ok(Json(statement))
}
