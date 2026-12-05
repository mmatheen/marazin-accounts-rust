//! The one place the Academy posts to the general ledger (`crate::actions::ledger`).

use laravel::time::civil::Date;

use crate::actions::ledger::{self as general_ledger, Line, Posting};
use crate::models::academy::Batch;
use crate::models::{Basis, JournalEntry};

pub const RECEIVABLES: &str = "academy.receivables";
pub const DEFERRED_REVENUE: &str = "academy.deferred_revenue";
pub const COURSE_REVENUE: &str = "academy.course_revenue";
pub const PASS_THROUGH: &str = "academy.pass_through_liability";
pub const STUDENT_CREDIT: &str = "academy.student_credit";
pub const CASH_ON_HAND: &str = "academy.cash_on_hand";
pub const UNDEPOSITED: &str = "academy.undeposited_cash";
pub const BANK: &str = "academy.bank";
pub const REFUNDS_PAYABLE: &str = "academy.refunds_payable";
pub const MENTOR_EXPENSE: &str = "academy.mentor_expense";
pub const MENTOR_PAYABLE: &str = "academy.mentor_payable";
pub const COMMISSION_EXPENSE: &str = "academy.commission_expense";
pub const COMMISSION_PAYABLE: &str = "academy.commission_payable";

/// A ledger account: a role key the ledger maps per unit, or one of the unit's bank accounts.
#[derive(Clone, Copy, Debug)]
pub enum Account {
    Key(&'static str),
    Bank(u64),
}

impl From<&'static str> for Account {
    fn from(key: &'static str) -> Self {
        Account::Key(key)
    }
}

pub struct Journal {
    basis: Basis,
    source_type: &'static str,
    source_id: u64,
    posted_on: Date,
    location_id: u64,
    batch: Option<(u64, String)>,
    memo: String,
    lines: Vec<(Account, i64)>,
}

impl Journal {
    pub fn new(
        basis: Basis,
        source_type: &'static str,
        source_id: u64,
        posted_on: Date,
        location_id: u64,
        memo: impl Into<String>,
    ) -> Self {
        Self {
            basis,
            source_type,
            source_id,
            posted_on,
            location_id,
            batch: None,
            memo: memo.into(),
            lines: Vec::new(),
        }
    }

    /// A journal tagged with the batch's location and cost centre.
    pub fn for_batch(
        basis: Basis,
        source_type: &'static str,
        source_id: u64,
        posted_on: Date,
        batch: &Batch,
        memo: impl Into<String>,
    ) -> Self {
        let mut journal = Self::new(basis, source_type, source_id, posted_on, batch.location_id, memo);
        journal.batch = Some((batch.id, batch.code.clone()));
        journal
    }

    /// Debits `cents`; a negative amount credits instead, and zero adds no line.
    pub fn debit(mut self, account: impl Into<Account>, cents: i64) -> Self {
        if cents != 0 {
            self.lines.push((account.into(), cents));
        }
        self
    }

    pub fn credit(self, account: impl Into<Account>, cents: i64) -> Self {
        self.debit(account, -cents)
    }
}

/// Posts a balanced journal once per source and basis; posting the same source again returns the
/// first entry. A journal with no non-zero lines posts nothing.
pub async fn post(journal: Journal) -> laravel::Result<Option<JournalEntry>> {
    if journal.lines.is_empty() {
        return Ok(None);
    }

    let unit = super::unit().await?;

    let cost_centre = match &journal.batch {
        Some((batch_id, code)) => Some(
            general_ledger::cost_centre_for(unit.id, "batch", *batch_id, code)
                .await?
                .id,
        ),
        None => None,
    };

    let lines = journal.lines.iter().map(|(account, cents)| {
        let line = match (*account, *cents > 0) {
            (Account::Key(key), true) => Line::debit(key, *cents),
            (Account::Key(key), false) => Line::credit(key, -cents),
            (Account::Bank(_), true) => Line::debit(BANK, *cents),
            (Account::Bank(_), false) => Line::credit(BANK, -cents),
        };

        // Bank accounts get their own ledger accounts with the banking module; until then they
        // share `academy.bank` and the line notes which account it was...
        let line = match account {
            Account::Bank(id) => line.description(format!("Bank account {id}")),
            Account::Key(_) => line,
        };

        line.cost_centre(cost_centre)
    });

    let entry = general_ledger::post(
        Posting::new(
            unit.id,
            journal.location_id,
            journal.posted_on,
            journal.source_type,
            journal.memo,
        )
        .source_id(journal.source_id)
        .basis(journal.basis)
        .lines(lines),
    )
    .await?;

    Ok(Some(entry))
}
