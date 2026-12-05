use laravel::db;
use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Basis, Frequency};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, db::Json)]
pub struct JournalTemplateLine {
    pub account_id: u64,
    #[serde(default)]
    pub debit_cents: i64,
    #[serde(default)]
    pub credit_cents: i64,
    pub cost_centre_id: Option<u64>,
    pub description: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RecurringJournalStatus {
    PendingApproval,
    Active,
    Rejected,
    Paused,
    Ended,
}

/// A journal approved once and then posted on every run (rent accruals, depreciation).
#[model]
pub struct RecurringJournal {
    pub id: u64,
    pub business_unit_id: u64,
    pub location_id: u64,
    pub memo: String,
    pub basis: Basis,
    pub frequency: Frequency,
    pub next_run_on: Date,
    pub ends_on: Option<Date>,
    pub lines: db::Json<Vec<JournalTemplateLine>>,
    pub status: RecurringJournalStatus,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
