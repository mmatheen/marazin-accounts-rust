use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::ApprovalStatus;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RefundSettlement {
    Cash,
    StudentCredit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RefundBearer {
    Mentor,
    Company,
}

#[model(table = "academy_refunds")]
pub struct Refund {
    pub id: u64,
    pub enrolment_id: u64,
    pub amount_cents: i64,
    #[default]
    pub admin_deduction_cents: i64,
    pub settlement: RefundSettlement,
    pub reason: String,
    #[default]
    pub approval_status: ApprovalStatus,
    pub approval_request_id: Option<u64>,
    pub requested_by: u64,
    pub borne_by: Option<RefundBearer>,
    pub mentor_assignment_id: Option<u64>,
    pub mentor_payout_id: Option<u64>,
    pub credit_note_number: Option<String>,
    pub settled_on: Option<Date>,
    pub paid_from_bank_account_id: Option<u64>,
    #[default]
    pub paid_in_cash: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Refund {
    /// What leaves the Academy: the refund less the admin deduction it keeps.
    pub fn net_cents(&self) -> i64 {
        self.amount_cents - self.admin_deduction_cents
    }
}
