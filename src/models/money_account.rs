use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::Account;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MoneyAccountKind {
    Bank,
    PettyCash,
    Card,
}

/// A bank account, petty cash box or company card, each backed by its own ledger account.
#[model]
pub struct MoneyAccount {
    pub id: u64,
    pub business_unit_id: u64,
    pub kind: MoneyAccountKind,
    pub name: String,
    pub bank_name: Option<String>,
    pub account_number: Option<String>,
    #[default]
    pub currency: String,
    pub account_id: u64,
    #[default]
    pub float_cents: i64,
    pub custodian_id: Option<u64>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub account: BelongsTo<Account>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TransferStatus {
    PendingApproval,
    Completed,
    Rejected,
}

#[model]
pub struct FundTransfer {
    pub id: u64,
    pub from_money_account_id: u64,
    pub to_money_account_id: u64,
    pub location_id: u64,
    pub transferred_on: Date,
    pub amount_cents: i64,
    pub reference: Option<String>,
    pub memo: Option<String>,
    pub status: TransferStatus,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct PettyCashVoucher {
    pub id: u64,
    pub money_account_id: u64,
    pub location_id: u64,
    pub number: String,
    pub spent_on: Date,
    pub account_id: u64,
    pub cost_centre_id: Option<u64>,
    pub description: String,
    pub paid_to: Option<String>,
    pub amount_cents: i64,
    pub attachment_path: Option<String>,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct PettyCashCount {
    pub id: u64,
    pub money_account_id: u64,
    pub location_id: u64,
    pub counted_on: Date,
    pub counted_cents: i64,
    pub book_cents: i64,
    pub difference_cents: i64,
    pub notes: Option<String>,
    pub counted_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
