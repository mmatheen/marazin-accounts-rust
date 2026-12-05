use laravel::model::model;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::ApprovalStatus;

#[model(table = "academy_sales_agents")]
pub struct SalesAgent {
    pub id: u64,
    pub name: String,
    pub user_id: Option<u64>,
    pub employee_id: Option<u64>,
    #[default]
    pub active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "academy_sales_targets")]
pub struct SalesTarget {
    pub id: u64,
    pub sales_agent_id: u64,
    pub starts_on: Date,
    pub ends_on: Date,
    pub target_cents: i64,
    pub base_rate_bps: i32,
    pub bonus_rate_bps: i32,
    pub set_by: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "academy_commission_payouts")]
pub struct CommissionPayout {
    pub id: u64,
    pub sales_target_id: u64,
    pub collected_cents: i64,
    pub refunds_cents: i64,
    pub achievement_bps: i32,
    pub suggested_cents: i64,
    pub approved_cents: Option<i64>,
    pub approval_note: Option<String>,
    #[default]
    pub approval_status: ApprovalStatus,
    pub approval_request_id: Option<u64>,
    pub paid_on: Option<Date>,
    pub paid_from_bank_account_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
