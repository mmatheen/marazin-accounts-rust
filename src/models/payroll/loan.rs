use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use super::{ApprovalStatus, Employee};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum LoanKind {
    /// Recovered in full from the next run.
    Advance,
    /// Recovered by instalments.
    Loan,
}

/// A salary advance or staff loan (spec 4.4). Approved ones are recovered by payroll from `recover_from` on.
#[model]
pub struct StaffLoan {
    pub id: u64,
    pub employee_id: u64,
    pub business_unit_id: u64,
    pub kind: LoanKind,
    pub amount: Decimal,
    pub instalment: Decimal,
    pub balance: Decimal,
    pub recover_from: Date,
    #[default]
    pub settle_in_full: bool,
    pub reason: String,
    #[default]
    pub status: ApprovalStatus,
    pub paid_out_on: Option<Date>,
    pub requested_by: Option<u64>,
    pub approval_request_id: Option<u64>,
    pub decided_at: Option<Timestamp>,
    pub rejection_reason: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub employee: BelongsTo<Employee>,
}

#[model]
pub struct LoanRecovery {
    pub id: u64,
    pub staff_loan_id: u64,
    pub payroll_run_id: u64,
    pub amount: Decimal,
    pub closing_balance: Decimal,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
