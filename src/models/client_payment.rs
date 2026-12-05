use laravel::model::{HasMany, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

#[model]
pub struct ClientPayment {
    pub id: u64,
    pub business_unit_id: u64,
    pub location_id: u64,
    pub client_id: u64,
    pub account_id: u64,
    pub number: String,
    pub received_on: Date,
    pub amount_cents: i64,
    pub method: String,
    pub reference: Option<String>,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub allocations: HasMany<ClientPaymentAllocation>,
}

#[model]
pub struct ClientPaymentAllocation {
    pub id: u64,
    pub client_payment_id: u64,
    pub invoice_id: u64,
    pub amount_cents: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct CreditNote {
    pub id: u64,
    pub invoice_id: u64,
    pub number: String,
    pub issued_on: Date,
    pub amount_cents: i64,
    pub reason: String,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RefundStatus {
    Requested,
    Paid,
    Rejected,
}

#[model]
pub struct ClientRefund {
    pub id: u64,
    pub invoice_id: u64,
    pub account_id: u64,
    pub paid_on: Date,
    pub amount_cents: i64,
    pub reason: String,
    pub status: RefundStatus,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
