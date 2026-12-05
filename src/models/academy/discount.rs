use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::ApprovalStatus;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DiscountKind {
    EarlyBird,
    Scholarship,
    Sibling,
    Referral,
    ConsultationCredit,
    Management,
    BatchTransfer,
}

#[model(table = "academy_discounts")]
pub struct Discount {
    pub id: u64,
    pub enrolment_id: u64,
    pub kind: DiscountKind,
    pub description: String,
    pub amount_cents: i64,
    #[default]
    pub approval_status: ApprovalStatus,
    pub approval_request_id: Option<u64>,
    pub requested_by: u64,
    pub applied_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
