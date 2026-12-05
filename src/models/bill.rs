use laravel::model::{BelongsTo, HasMany, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

#[model]
pub struct Vendor {
    pub id: u64,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    #[default]
    pub credit_days: i32,
    #[default]
    pub currency: String,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A bill is owed to the vendor and paid later; an expense was paid at once from `paid_from_account_id`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum BillKind {
    Bill,
    Expense,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum BillStatus {
    Draft,
    PendingApproval,
    Open,
    PartiallyPaid,
    Paid,
    Void,
    Rejected,
}

#[model]
pub struct Bill {
    pub id: u64,
    pub business_unit_id: u64,
    pub location_id: u64,
    pub vendor_id: Option<u64>,
    pub kind: BillKind,
    pub number: Option<String>,
    pub vendor_reference: Option<String>,
    pub bill_date: Date,
    pub due_on: Date,
    pub status: BillStatus,
    #[default]
    pub currency: String,
    pub exchange_rate: Option<Decimal>,
    #[default]
    pub total_cents: i64,
    pub foreign_total_cents: Option<i64>,
    #[default]
    pub paid_cents: i64,
    #[default]
    pub credited_cents: i64,
    pub paid_from_account_id: Option<u64>,
    pub journal_entry_id: Option<u64>,
    pub attachment_path: Option<String>,
    pub notes: Option<String>,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub lines: HasMany<BillLine>,
    #[belongs_to]
    pub vendor: BelongsTo<Option<Vendor>>,
}

impl Bill {
    pub fn outstanding_cents(&self) -> i64 {
        self.total_cents - self.paid_cents - self.credited_cents
    }

    pub fn is_open(&self) -> bool {
        matches!(self.status, BillStatus::Open | BillStatus::PartiallyPaid)
    }

    pub fn is_foreign(&self) -> bool {
        self.currency != "LKR"
    }

    pub fn settled_status(&self) -> BillStatus {
        if self.outstanding_cents() <= 0 {
            BillStatus::Paid
        } else if self.paid_cents > 0 || self.credited_cents > 0 {
            BillStatus::PartiallyPaid
        } else {
            BillStatus::Open
        }
    }
}

/// One line of a bill. A line may belong to another unit, which splits a shared cost across units.
#[model]
pub struct BillLine {
    pub id: u64,
    pub bill_id: u64,
    pub business_unit_id: u64,
    pub account_id: u64,
    pub cost_centre_id: Option<u64>,
    pub description: String,
    pub amount_cents: i64,
    pub foreign_amount_cents: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct VendorPayment {
    pub id: u64,
    pub business_unit_id: u64,
    pub location_id: u64,
    pub vendor_id: u64,
    pub account_id: u64,
    pub number: String,
    pub paid_on: Date,
    pub amount_cents: i64,
    pub method: String,
    pub reference: Option<String>,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub allocations: HasMany<VendorPaymentAllocation>,
}

#[model]
pub struct VendorPaymentAllocation {
    pub id: u64,
    pub vendor_payment_id: u64,
    pub bill_id: u64,
    pub amount_cents: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct VendorCredit {
    pub id: u64,
    pub bill_id: u64,
    pub number: String,
    pub issued_on: Date,
    pub amount_cents: i64,
    pub reason: String,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
