use laravel::db;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::access;
use crate::actions::ledger;
use crate::approvals::{self, NewApproval};
use crate::audit::{self, Entry};
use crate::models::{Action, ApprovalRequest, BusinessUnit, LedgerPeriod, Module, TransactionType, User};

#[laravel::input]
#[validate(authenticated)]
pub struct PeriodInput {
    #[validate(required, exists(BusinessUnit::id))]
    pub business_unit_id: u64,
    #[validate(required)]
    pub month: Date,
}

/// Closes a month. Postings dated in it are refused until it is re-opened.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<PeriodInput>,
) -> laravel::Result<(StatusCode, Json<LedgerPeriod>)> {
    access::authorize(&user, Module::Ledger, Action::Approve, Some(input.business_unit_id)).await?;

    let period = db::transaction(async |_| {
        let period = ledger::close_period(input.business_unit_id, input.month, Some(user.id)).await?;

        audit::record(
            Some(&user),
            Entry::new("ledger_period.closed", "ledger_period", period.id)
                .unit(period.business_unit_id)
                .after(&period),
        )
        .await?;

        Ok(period)
    })
    .await?;

    Ok((StatusCode::CREATED, Json(period)))
}

/// Re-opening a closed month always goes through approval first.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    ledger_period: LedgerPeriod,
) -> laravel::Result<(StatusCode, Json<ApprovalRequest>)> {
    access::authorize(
        &user,
        Module::Ledger,
        Action::Edit,
        Some(ledger_period.business_unit_id),
    )
    .await?;
    laravel::abort_unless(ledger_period.is_closed(), 404)?;

    let request = approvals::submit(
        &user,
        NewApproval {
            transaction_type: TransactionType::PeriodReopen,
            business_unit_id: ledger_period.business_unit_id,
            amount: Decimal::from(0),
            subject_type: "ledger_period".into(),
            subject_id: Some(ledger_period.id),
            summary: format!("Re-open {}", ledger_period.starts_on),
            payload: serde_json::json!({ "starts_on": ledger_period.starts_on }),
        },
    )
    .await?;

    Ok((StatusCode::ACCEPTED, Json(request)))
}
