use laravel::http::Created;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::audit::{self, Entry};
use crate::models::{InvestorAgreement, InvestorAgreementPolicy, InvestorPayout, User};

#[laravel::input(fills = InvestorPayout)]
#[validate(authenticated)]
pub struct NewPayout {
    #[validate(required)]
    paid_on: Date,
    #[validate(required, min_value(0.01))]
    amount: Decimal,
    #[validate(max_length(100))]
    reference: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    agreement: InvestorAgreement,
) -> laravel::Result<Json<Vec<InvestorPayout>>> {
    user.authorize(InvestorAgreementPolicy::view, &agreement).await?;

    Ok(Json(agreement.payouts().order_by(InvestorPayout::paid_on).get().await?))
}

/// Records a payout already made through the bank. Posting it to the ledger is the
/// ledger module's job once it exists...
pub async fn store(
    Authenticated(user): Authenticated<User>,
    agreement: InvestorAgreement,
    Valid(input): Valid<NewPayout>,
) -> laravel::Result<Created<InvestorPayout>> {
    user.authorize(InvestorAgreementPolicy::edit, &agreement).await?;

    let payout = create!(InvestorPayout {
        investor_agreement: &agreement,
        ..input
    })
    .await?;
    audit::record(
        Some(&user),
        Entry::new("investor_payout.recorded", "investor_payout", payout.id)
            .unit(agreement.business_unit_id)
            .after(&payout),
    )
    .await?;

    Ok(Created(payout))
}
