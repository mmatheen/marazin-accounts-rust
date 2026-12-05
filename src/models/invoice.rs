use laravel::db;
use laravel::model::{BelongsTo, HasMany, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::Client;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum InvoiceType {
    Milestone,
    Licence,
    Advance,
    Retainer,
    Reseller,
    Recurring,
    Service,
}

impl InvoiceType {
    /// The ledger key a line credits when it names no account of its own.
    pub fn revenue_key(self) -> &'static str {
        match self {
            InvoiceType::Milestone => "billing.revenue.project",
            InvoiceType::Licence => "billing.revenue.licence",
            InvoiceType::Advance => "billing.customer_advances",
            InvoiceType::Retainer => "billing.revenue.retainer",
            InvoiceType::Reseller => "billing.revenue.reseller",
            InvoiceType::Recurring => "billing.revenue.recurring",
            InvoiceType::Service => "billing.revenue.marketing",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum InvoiceStatus {
    Draft,
    Issued,
    PartiallyPaid,
    Paid,
    Void,
}

#[model]
pub struct Invoice {
    pub id: u64,
    pub business_unit_id: u64,
    pub location_id: u64,
    pub client_id: u64,
    pub project_id: Option<u64>,
    pub quotation_id: Option<u64>,
    pub recurring_invoice_id: Option<u64>,
    pub number: Option<String>,
    pub invoice_type: InvoiceType,
    pub status: InvoiceStatus,
    pub issued_on: Date,
    pub due_on: Date,
    #[default]
    pub discount_cents: i64,
    #[default]
    pub tax_cents: i64,
    #[default]
    pub total_cents: i64,
    #[default]
    pub paid_cents: i64,
    #[default]
    pub credited_cents: i64,
    #[default]
    pub refunded_cents: i64,
    pub notes: Option<String>,
    pub journal_entry_id: Option<u64>,
    pub reminded_at: Option<Timestamp>,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub lines: HasMany<InvoiceLine>,
    #[belongs_to]
    pub client: BelongsTo<Client>,
}

impl Invoice {
    /// What the client still owes; negative when they hold a credit that can be refunded.
    pub fn outstanding_cents(&self) -> i64 {
        self.total_cents - self.paid_cents - self.credited_cents + self.refunded_cents
    }

    pub fn is_open(&self) -> bool {
        matches!(self.status, InvoiceStatus::Issued | InvoiceStatus::PartiallyPaid)
    }

    /// The status the amounts imply, for an invoice that has been issued.
    pub fn settled_status(&self) -> InvoiceStatus {
        if self.outstanding_cents() <= 0 {
            InvoiceStatus::Paid
        } else if self.paid_cents > 0 || self.credited_cents > 0 {
            InvoiceStatus::PartiallyPaid
        } else {
            InvoiceStatus::Issued
        }
    }
}

#[model]
pub struct InvoiceLine {
    pub id: u64,
    pub invoice_id: u64,
    pub account_id: Option<u64>,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price_cents: i64,
    pub amount_cents: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Frequency {
    Monthly,
    Quarterly,
    Yearly,
}

impl Frequency {
    pub fn months(self) -> i32 {
        match self {
            Frequency::Monthly => 1,
            Frequency::Quarterly => 3,
            Frequency::Yearly => 12,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, db::Json)]
pub struct TemplateLine {
    pub description: String,
    pub quantity: Decimal,
    pub unit_price_cents: i64,
    pub account_id: Option<u64>,
}

/// A hosting, AMC or SaaS schedule. `auto_issue` issues each invoice at once; otherwise it is
/// left as a draft for review.
#[model]
pub struct RecurringInvoice {
    pub id: u64,
    pub business_unit_id: u64,
    pub location_id: u64,
    pub client_id: u64,
    pub project_id: Option<u64>,
    pub name: String,
    pub frequency: Frequency,
    pub next_run_on: Date,
    pub ends_on: Option<Date>,
    #[default]
    pub auto_issue: bool,
    pub lines: db::Json<Vec<TemplateLine>>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
