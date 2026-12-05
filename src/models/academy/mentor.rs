use laravel::db::Json;
use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::ApprovalStatus;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MentorKind {
    Staff,
    Contract,
}

#[model(table = "academy_mentors")]
pub struct Mentor {
    pub id: u64,
    pub name: String,
    pub kind: MentorKind,
    pub employee_id: Option<u64>,
    pub phone: Option<String>,
    pub bank_account_no: Option<String>,
    #[default]
    pub active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentModel {
    RevenueShare,
    Fixed,
    Hourly,
    PerHead,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PayoutTiming {
    Monthly,
    BatchEnd,
    OnCollection,
}

#[model(table = "academy_mentor_assignments")]
pub struct MentorAssignment {
    pub id: u64,
    pub batch_id: u64,
    pub mentor_id: u64,
    pub model: PaymentModel,
    #[default]
    pub rate_bps: i32,
    #[default]
    pub amount_cents: i64,
    pub sessions_from: Option<i32>,
    pub sessions_to: Option<i32>,
    pub timing: PayoutTiming,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "academy_mentor_timesheets")]
pub struct MentorTimesheet {
    pub id: u64,
    pub mentor_assignment_id: u64,
    pub worked_on: Date,
    pub minutes: i32,
    pub notes: Option<String>,
    #[default]
    pub approval_status: ApprovalStatus,
    pub approval_request_id: Option<u64>,
    pub submitted_by: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PayoutChannel {
    Payroll,
    Payout,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PayoutStatement {
    pub batch_code: String,
    pub mentor_name: String,
    pub model: PaymentModel,
    pub students: i64,
    pub collections_cents: i64,
    pub refunds_cents: i64,
    pub approved_minutes: i64,
    pub refund_ids_deducted: Vec<u64>,
}

#[model(table = "academy_mentor_payouts")]
pub struct MentorPayout {
    pub id: u64,
    pub mentor_assignment_id: u64,
    pub through_on: Date,
    pub channel: PayoutChannel,
    pub earned_to_date_cents: i64,
    pub previously_paid_cents: i64,
    pub gross_cents: i64,
    pub refunds_deducted_cents: i64,
    pub amount_cents: i64,
    pub statement: Json<PayoutStatement>,
    #[default]
    pub approval_status: ApprovalStatus,
    pub approval_request_id: Option<u64>,
    pub paid_on: Option<Date>,
    pub paid_from_bank_account_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
