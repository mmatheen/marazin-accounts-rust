use laravel::db;
use laravel::time::civil::Date;

use super::{LedgerError, Line, Posting, post};
use crate::models::{Basis, JournalEntry};

#[derive(Clone, Debug)]
pub struct OpeningLine {
    pub account_id: u64,
    pub debit_cents: i64,
    pub credit_cents: i64,
    pub description: Option<String>,
}

/// Posts a unit's opening balances (from Zoho at cut-over) as one entry on both bases. Any
/// difference between the debits and credits given goes to opening balance equity. A unit has one
/// opening entry; reverse it to post a corrected one.
pub async fn post_opening_balances(
    business_unit_id: u64,
    location_id: u64,
    as_of: Date,
    lines: Vec<OpeningLine>,
    created_by_id: Option<u64>,
) -> laravel::Result<JournalEntry> {
    db::transaction(async |_| {
        let existing = db::query!(
            "SELECT COUNT(*) FROM journal_entries o
             WHERE o.business_unit_id = {business_unit_id}
               AND o.source_type = 'opening_balance'
               AND o.status = 'posted'
               AND NOT EXISTS (SELECT 1 FROM journal_entries r WHERE r.reversal_of_id = o.id)"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or_default();
        if existing > 0 {
            return Err(LedgerError::AlreadyPosted.into());
        }

        let debits: i64 = lines.iter().map(|line| line.debit_cents).sum();
        let credits: i64 = lines.iter().map(|line| line.credit_cents).sum();
        let mut posting = Posting::new(
            business_unit_id,
            location_id,
            as_of,
            "opening_balance",
            "Opening balances",
        )
        .basis(Basis::Both)
        .lines(lines.iter().map(|line| {
            let mut posted = Line::debit(line.account_id, line.debit_cents);
            posted.credit_cents = line.credit_cents;
            posted.description = line.description.clone();
            posted
        }));
        posting = match debits - credits {
            d if d > 0 => posting.line(Line::credit("ledger.opening_balance_equity", d)),
            d if d < 0 => posting.line(Line::debit("ledger.opening_balance_equity", -d)),
            _ => posting,
        };
        posting.created_by_id = created_by_id;

        Box::pin(post(posting)).await
    })
    .await
}
