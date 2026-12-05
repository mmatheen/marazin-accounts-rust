use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentStatus {
    Success,
    Pending,
    Cancelled,
    Failed,
    ChargedBack,
}

/// A payment reported by an online gateway. The Academy module matches it to the
/// student's invoice and sets `matched_at`.
#[model]
pub struct OnlinePayment {
    pub id: u64,
    pub gateway: String,
    pub order_id: String,
    pub payment_id: Option<String>,
    pub amount: Decimal,
    pub currency: String,
    pub status: PaymentStatus,
    pub method: Option<String>,
    pub payload: serde_json::Value,
    pub matched_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
