use laravel::db::Json;
use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use super::FeeKind;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InvoiceLine {
    pub kind: FeeKind,
    pub label: String,
    pub amount_cents: i64,
    pub pass_through: bool,
}

#[model(table = "academy_invoices")]
pub struct Invoice {
    pub id: u64,
    pub enrolment_id: u64,
    pub number: String,
    pub issued_on: Date,
    pub lines: Json<Vec<InvoiceLine>>,
    pub gross_cents: i64,
    #[default]
    pub discount_cents: i64,
    pub pass_through_cents: i64,
    pub revenue_cents: i64,
    #[default]
    pub pass_through_billed_cents: i64,
    #[default]
    pub revenue_billed_cents: i64,
    #[default]
    pub revenue_recognised_cents: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Invoice {
    pub fn deferred_revenue_cents(&self) -> i64 {
        self.revenue_billed_cents - self.revenue_recognised_cents
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum InstallmentStatus {
    Scheduled,
    Due,
    Paid,
    Uncollectable,
}

#[model(table = "academy_installments")]
pub struct Installment {
    pub id: u64,
    pub invoice_id: u64,
    pub sequence: i32,
    pub due_on: Date,
    pub amount_cents: i64,
    #[default]
    pub paid_cents: i64,
    #[default]
    pub pass_through_cents: i64,
    #[default]
    pub status: InstallmentStatus,
    pub posted_on: Option<Date>,
    pub reminded_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Installment {
    pub fn open_cents(&self) -> i64 {
        self.amount_cents - self.paid_cents
    }

    pub fn is_posted(&self) -> bool {
        self.posted_on.is_some()
    }

    pub fn is_open() -> laravel::db::Condition {
        Installment::status.is_in([InstallmentStatus::Scheduled, InstallmentStatus::Due])
    }
}

#[model(table = "academy_revenue_recognitions")]
pub struct RevenueRecognition {
    pub id: u64,
    pub invoice_id: u64,
    pub month: Date,
    pub amount_cents: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
