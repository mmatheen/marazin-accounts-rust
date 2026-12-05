use laravel::db;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::access;
use crate::actions::ledger::{self, OpeningLine};
use crate::audit::{self, Entry};
use crate::models::{Account, Action, BusinessUnit, JournalEntry, Location, Module, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewOpeningBalances {
    #[validate(required, exists(BusinessUnit::id))]
    business_unit_id: u64,
    #[validate(required, exists(Location::id))]
    location_id: u64,
    #[validate(required)]
    as_of: Date,
    #[validate(required, min_items(1), max_items(1000))]
    lines: Vec<OpeningLineFields>,
}

#[laravel::input]
pub struct OpeningLineFields {
    #[validate(required, exists(Account::id))]
    account_id: u64,
    #[serde(default)]
    #[validate(min_value(0))]
    debit_cents: i64,
    #[serde(default)]
    #[validate(min_value(0))]
    credit_cents: i64,
    #[validate(max_length(255))]
    description: Option<String>,
}

/// Posts a unit's opening trial balance. Needs ledger approve rights (Head of Finance).
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewOpeningBalances>,
) -> laravel::Result<(StatusCode, Json<JournalEntry>)> {
    access::authorize(&user, Module::Ledger, Action::Approve, Some(input.business_unit_id)).await?;

    let lines: Vec<OpeningLine> = input
        .lines
        .into_iter()
        .map(|line| OpeningLine {
            account_id: line.account_id,
            debit_cents: line.debit_cents,
            credit_cents: line.credit_cents,
            description: line.description,
        })
        .collect();

    let mut entry = db::transaction(async |_| {
        let entry = Box::pin(ledger::post_opening_balances(
            input.business_unit_id,
            input.location_id,
            input.as_of,
            lines.clone(),
            Some(user.id),
        ))
        .await?;

        audit::record(
            Some(&user),
            Entry::new("opening_balances.posted", "journal_entry", entry.id)
                .unit(entry.business_unit_id)
                .after(&entry),
        )
        .await?;

        Ok(entry)
    })
    .await?;
    entry.load(JournalEntry::lines).await?;

    Ok((StatusCode::CREATED, Json(entry)))
}
