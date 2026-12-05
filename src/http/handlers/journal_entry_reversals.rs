use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::access;
use crate::actions::ledger::LedgerError;
use crate::approvals::{self, NewApproval};
use crate::models::{Action, ApprovalRequest, JournalEntry, Module, TransactionType, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewReversal {
    #[validate(required)]
    entry_date: Date,
    #[validate(required, max_length(2000))]
    memo: String,
}

/// Asks for approval to reverse a posted entry. Posted entries are never edited in place: an
/// approved correction posts the mirror entry, referencing the original.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    journal_entry: JournalEntry,
    Valid(input): Valid<NewReversal>,
) -> laravel::Result<(StatusCode, Json<ApprovalRequest>)> {
    access::authorize(
        &user,
        Module::Ledger,
        Action::Edit,
        Some(journal_entry.business_unit_id),
    )
    .await?;

    if !journal_entry.is_posted() {
        return Err(LedgerError::NotPosted.into());
    }

    let total_cents: i64 = journal_entry
        .lines()
        .get()
        .await?
        .iter()
        .map(|line| line.debit_cents)
        .sum();

    let request = approvals::submit(
        &user,
        NewApproval {
            transaction_type: TransactionType::PostedEntryEdit,
            business_unit_id: journal_entry.business_unit_id,
            amount: Decimal::from(total_cents) / Decimal::from(100),
            subject_type: "journal_entry_reversal".into(),
            subject_id: Some(journal_entry.id),
            summary: format!(
                "Reverse {}: {}",
                journal_entry.number.as_deref().unwrap_or("draft"),
                input.memo
            ),
            payload: serde_json::json!({ "entry_date": input.entry_date, "memo": input.memo }),
        },
    )
    .await?;

    Ok((StatusCode::CREATED, Json(request)))
}
