use laravel::model::{BelongsTo, HasMany, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{BusinessUnit, Role, User};

/// The transactions that go through approval (spec section 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TransactionType {
    Refund,
    Discount,
    Expense,
    FundTransfer,
    InvoiceEditAfterPayment,
    PostedEntryEdit,
    PayrollRun,
    SalaryChange,
    LoanOrAdvance,
    ManualJournal,
    PeriodReopen,
    AttendanceCorrection,
    LeaveRequest,
    Quotation,
    Commission,
    MentorPayout,
    MentorTimesheet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Rejected,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Approved,
    Rejected,
    Resubmitted,
}

#[model]
pub struct ApprovalRule {
    pub id: u64,
    pub transaction_type: TransactionType,
    pub business_unit_id: Option<u64>,
    #[default]
    pub min_amount: Decimal,
    pub max_amount: Option<Decimal>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub levels: HasMany<ApprovalRuleLevel>,
}

impl ApprovalRule {
    pub fn covers(&self, amount: &Decimal) -> bool {
        *amount >= self.min_amount && self.max_amount.as_ref().is_none_or(|max| amount <= max)
    }
}

#[model]
pub struct ApprovalRuleLevel {
    pub id: u64,
    pub approval_rule_id: u64,
    pub level: i32,
    pub role_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub role: BelongsTo<Role>,
}

#[model]
pub struct ApprovalRequest {
    pub id: u64,
    pub transaction_type: TransactionType,
    pub business_unit_id: u64,
    pub amount: Decimal,
    pub subject_type: String,
    pub subject_id: Option<u64>,
    pub summary: String,
    #[default]
    pub payload: serde_json::Value,
    pub approval_rule_id: Option<u64>,
    #[default]
    pub current_level: i32,
    #[default]
    pub total_levels: i32,
    #[default]
    pub status: ApprovalStatus,
    pub requested_by: u64,
    pub decided_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub business_unit: BelongsTo<BusinessUnit>,
    #[has_many]
    pub actions: HasMany<ApprovalAction>,
}

#[model]
pub struct ApprovalAction {
    pub id: u64,
    pub approval_request_id: u64,
    pub level: i32,
    pub user_id: u64,
    pub decision: Decision,
    pub reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
