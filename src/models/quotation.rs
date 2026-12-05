use laravel::model::{BelongsTo, HasMany, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::Client;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum QuotationStatus {
    Draft,
    PendingApproval,
    Approved,
    Rejected,
    Converted,
}

#[model]
pub struct Quotation {
    pub id: u64,
    pub business_unit_id: u64,
    pub client_id: u64,
    pub number: String,
    pub issued_on: Date,
    pub valid_until: Option<Date>,
    pub status: QuotationStatus,
    pub project_name: Option<String>,
    pub notes: Option<String>,
    #[default]
    pub discount_cents: i64,
    #[default]
    pub total_cents: i64,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub lines: HasMany<QuotationLine>,
    #[belongs_to]
    pub client: BelongsTo<Client>,
}

#[model]
pub struct QuotationLine {
    pub id: u64,
    pub quotation_id: u64,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price_cents: i64,
    pub amount_cents: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
