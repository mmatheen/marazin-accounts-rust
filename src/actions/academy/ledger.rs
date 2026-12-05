//! The one place the Academy posts to the general ledger (`crate::actions::ledger`).

use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::actions::ledger::{self as general_ledger, AccountRef, Line, Posting};
use crate::models::academy::Batch;
use crate::models::{Basis, JournalEntry, MoneyAccount, MoneyAccountKind};

pub const RECEIVABLES: &str = "academy.receivables";
pub const DEFERRED_REVENUE: &str = "academy.deferred_revenue";
pub const COURSE_REVENUE: &str = "academy.course_revenue";
pub const PASS_THROUGH: &str = "academy.pass_through_liability";
pub const STUDENT_CREDIT: &str = "academy.student_credit";
pub const CASH_ON_HAND: &str = "academy.cash_on_hand";
pub const PAYHERE_CLEARING: &str = "academy.payhere_clearing";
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

    let mut lines = Vec::with_capacity(journal.lines.len());

    for (account, cents) in &journal.lines {
        let account: AccountRef = match account {
            Account::Key(key) => (*key).into(),
            Account::Bank(id) => bank_ledger_account(*id, unit.id).await?.into(),
        };
        let line = if *cents > 0 {
            Line::debit(account, *cents)
        } else {
            Line::credit(account, -cents)
        };

        lines.push(line.cost_centre(cost_centre));
    }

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

/// The ledger account behind one of the Academy's bank accounts from the banking module.
async fn bank_ledger_account(money_account_id: u64, unit_id: u64) -> laravel::Result<u64> {
    match MoneyAccount::find(money_account_id).await? {
        Some(money) if money.business_unit_id == unit_id && money.kind == MoneyAccountKind::Bank && money.is_active => {
            Ok(money.account_id)
        }
        _ => invalid!(bank_account_id => "Choose one of the Academy's active bank accounts."),
    }
}
