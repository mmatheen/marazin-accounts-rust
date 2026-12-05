use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::access;
use crate::actions::banking::{self, ReconciliationSummary};
use crate::audit::{self, Entry};
use crate::models::{Action, BankReconciliation, Module, MoneyAccount, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewReconciliation {
    #[validate(required)]
    statement_date: Date,
    statement_balance_cents: i64,
}

#[derive(Serialize)]
pub struct Reconciled {
    reconciliation: BankReconciliation,
    summary: ReconciliationSummary,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    money_account: MoneyAccount,
    Valid(input): Valid<NewReconciliation>,
) -> laravel::Result<(StatusCode, Json<Reconciled>)> {
    access::authorize(
        &user,
        Module::Banking,
        Action::Edit,
        Some(money_account.business_unit_id),
    )
    .await?;

    let (reconciliation, summary) = banking::reconcile(
        &money_account,
        input.statement_date,
        input.statement_balance_cents,
        Some(user.id),
    )
    .await?;

    audit::record(
        Some(&user),
        Entry::new("bank.reconciled", "bank_reconciliation", reconciliation.id)
            .unit(money_account.business_unit_id)
            .after(&reconciliation),
    )
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(Reconciled {
            reconciliation,
            summary,
        }),
    ))
}
