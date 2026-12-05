use laravel::http::Created;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::access;
use crate::actions::investor_statements;
use crate::audit::{self, Entry};
use crate::models::{
    Action, BusinessUnit, Investor, InvestorAgreement, InvestorAgreementPolicy, InvestorPayout, InvestorPolicy,
    InvestorStatement, Module, PayoutFrequency, ProfitBasis, ScopeType, User,
};
use crate::support::profit_share::MinimumPayout;

#[laravel::input(fills = InvestorAgreement)]
#[validate(authenticated)]
pub struct NewAgreement {
    #[validate(required, max_length(50), unique(InvestorAgreement::reference))]
    reference: String,
    #[validate(required, exists(BusinessUnit::id))]
    business_unit_id: u64,
    #[validate(required)]
    scope_type: ScopeType,
    /// For a unit-wide agreement this is the business unit's id.
    #[validate(required)]
    scope_id: u64,
    #[validate(required, max_length(255))]
    scope_name: String,
    #[validate(required, min_value(0))]
    amount: Decimal,
    #[validate(required, min_value(0), max_value(100))]
    profit_share_percent: Decimal,
    #[validate(required)]
    starts_on: Date,
    #[validate(after(starts_on))]
    ends_on: Option<Date>,
    #[validate(required)]
    payout_frequency: PayoutFrequency,
    #[validate(required)]
    profit_basis: ProfitBasis,
    #[validate(required)]
    minimum_payout: MinimumPayout,
    #[validate(min_value(0))]
    #[serde(default)]
    minimum_payout_amount: Decimal,
    #[validate(required)]
    carries_losses_forward: bool,
}

#[derive(Serialize)]
pub struct AgreementDetail {
    #[serde(flatten)]
    agreement: InvestorAgreement,
    statements: Vec<InvestorStatement>,
    payouts: Vec<InvestorPayout>,
    payable_balance: Decimal,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    investor: Investor,
) -> laravel::Result<Json<Vec<InvestorAgreement>>> {
    user.authorize(InvestorPolicy::view, &investor).await?;

    Ok(Json(
        investor
            .agreements()
            .order_by(InvestorAgreement::starts_on)
            .get()
            .await?,
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    investor: Investor,
    Valid(input): Valid<NewAgreement>,
) -> laravel::Result<Created<InvestorAgreement>> {
    access::authorize(&user, Module::Investors, Action::Create, Some(input.business_unit_id)).await?;
    if input.scope_type == ScopeType::Unit && input.scope_id != input.business_unit_id {
        laravel::validation::invalid!(scope_id => "A unit-wide agreement's scope must be its business unit.");
    }

    let agreement = create!(InvestorAgreement {
        investor: &investor,
        ..input
    })
    .await?;
    audit::record(
        Some(&user),
        Entry::new("investor_agreement.created", "investor_agreement", agreement.id)
            .unit(agreement.business_unit_id)
            .after(&agreement),
    )
    .await?;

    Ok(Created(agreement))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    agreement: InvestorAgreement,
) -> laravel::Result<Json<AgreementDetail>> {
    user.authorize(InvestorAgreementPolicy::view, &agreement).await?;

    let statements = agreement.statements().order_by(InvestorStatement::period).get().await?;
    let payouts = agreement.payouts().order_by(InvestorPayout::paid_on).get().await?;
    let payable_balance = investor_statements::payable_balance(&agreement).await?;

    Ok(Json(AgreementDetail {
        agreement,
        statements,
        payouts,
        payable_balance,
    }))
}
