use laravel::model::{BelongsTo, HasMany, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Account, Location};

/// Which reports an entry feeds: accrual reports read `Both` and `Accrual`, cash reports read `Both` and `Cash`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Basis {
    Both,
    Accrual,
    Cash,
}

impl Basis {
    pub fn included(self) -> [Basis; 2] {
        match self {
            Basis::Cash => [Basis::Both, Basis::Cash],
            Basis::Accrual | Basis::Both => [Basis::Both, Basis::Accrual],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EntryStatus {
    Draft,
    Posted,
}

#[model]
pub struct JournalEntry {
    pub id: u64,
    pub business_unit_id: u64,
    pub location_id: u64,
    pub number: Option<String>,
    pub entry_date: Date,
    pub basis: Basis,
    pub status: EntryStatus,
    pub memo: String,
    pub source_type: String,
    pub source_id: Option<u64>,
    pub reversal_of_id: Option<u64>,
    pub posted_at: Option<Timestamp>,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub lines: HasMany<JournalLine>,
    #[belongs_to]
    pub location: BelongsTo<Location>,
}

impl JournalEntry {
    pub fn is_posted(&self) -> bool {
        self.status == EntryStatus::Posted
    }
}

#[model]
pub struct JournalLine {
    pub id: u64,
    pub journal_entry_id: u64,
    pub account_id: u64,
    pub location_id: u64,
    pub cost_centre_id: Option<u64>,
    pub counterparty_unit_id: Option<u64>,
    #[default]
    pub debit_cents: i64,
    #[default]
    pub credit_cents: i64,
    pub description: Option<String>,
    #[default]
    pub currency: String,
    pub foreign_amount_cents: Option<i64>,
    pub exchange_rate: Option<Decimal>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub journal_entry: BelongsTo<JournalEntry>,
    #[belongs_to]
    pub account: BelongsTo<Account>,
}
