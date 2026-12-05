use laravel::db::Json;
use laravel::model::{BelongsTo, HasMany, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use super::{Employee, Employment};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RunKind {
    Regular,
    Bonus,
    Arrears,
    FinalSettlement,
    Correction,
}

impl RunKind {
    pub fn is_off_cycle(self) -> bool {
        self != RunKind::Regular
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Draft,
    Calculated,
    PendingApproval,
    Approved,
    Rejected,
    Locked,
}

/// One payroll run for one unit and month (spec 4.5). `period` is the first day of the month paid.
#[model]
pub struct PayrollRun {
    pub id: u64,
    pub business_unit_id: u64,
    pub period: Date,
    #[default]
    pub kind: RunKind,
    pub employee_id: Option<u64>,
    pub corrects_run_id: Option<u64>,
    pub attendance_from: Date,
    pub attendance_to: Date,
    pub pay_date: Date,
    #[default]
    pub status: RunStatus,
    pub approval_request_id: Option<u64>,
    pub notes: Option<String>,
    #[default]
    pub headcount: i32,
    #[default]
    pub gross_earnings: Decimal,
    #[default]
    pub total_deductions: Decimal,
    #[default]
    pub net_pay: Decimal,
    #[default]
    pub epf_employee: Decimal,
    #[default]
    pub epf_employer: Decimal,
    #[default]
    pub etf: Decimal,
    #[default]
    pub apit: Decimal,
    #[default]
    pub employer_cost: Decimal,
    pub created_by: Option<u64>,
    pub calculated_at: Option<Timestamp>,
    pub locked_at: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[has_many]
    pub payslips: HasMany<Payslip>,
    #[has_many]
    pub inputs: HasMany<PayrollRunInput>,
}

impl PayrollRun {
    pub fn is_locked(&self) -> bool {
        self.status == RunStatus::Locked
    }

    pub fn is_editable(&self) -> bool {
        matches!(
            self.status,
            RunStatus::Draft | RunStatus::Calculated | RunStatus::Rejected
        )
    }

    pub fn reference(&self) -> String {
        format!("PAY-{}-{}", self.period.strftime("%Y%m"), self.id)
    }
}

/// A variable amount for one employee in one run, such as commission, incentive, bonus or a mentor payout.
#[model]
pub struct PayrollRunInput {
    pub id: u64,
    pub payroll_run_id: u64,
    pub employee_id: u64,
    pub component_code: String,
    pub amount: Decimal,
    pub note: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub employee: BelongsTo<Employee>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PayslipLine {
    pub code: String,
    pub name: String,
    pub amount: Decimal,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PayslipRecovery {
    pub staff_loan_id: u64,
    pub is_advance: bool,
    pub recovered: Decimal,
    pub closing_balance: Decimal,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PayslipLeave {
    pub leave_type: String,
    pub taken: Decimal,
    pub paid: Decimal,
    pub unpaid: Decimal,
    pub closing_balance: Decimal,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct PayslipAttendance {
    pub absent_days: Decimal,
    pub unpaid_leave_days: Decimal,
    pub late_minutes: Decimal,
    pub ot_hours: Decimal,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PayslipVariance {
    pub field: String,
    pub previous: Decimal,
    pub current: Decimal,
    pub change: Decimal,
    pub outlier: bool,
}

/// One employee's pay in one run: the payslip figures for their employment in the run's unit.
#[model]
pub struct Payslip {
    pub id: u64,
    pub payroll_run_id: u64,
    pub employee_id: u64,
    pub employment_id: u64,
    pub business_unit_id: u64,
    pub earnings: Json<Vec<PayslipLine>>,
    pub deductions: Json<Vec<PayslipLine>>,
    pub gross_earnings: Decimal,
    pub no_pay_days: Decimal,
    pub epf_base: Decimal,
    pub apit_base: Decimal,
    pub epf_employee: Decimal,
    pub apit: Decimal,
    pub epf_employer: Decimal,
    pub etf: Decimal,
    pub total_deductions: Decimal,
    pub net_pay: Decimal,
    pub employer_cost: Decimal,
    #[default]
    pub loan_recoveries: Json<Vec<PayslipRecovery>>,
    #[default]
    pub leave: Json<Vec<PayslipLeave>>,
    pub attendance: Json<PayslipAttendance>,
    #[default]
    pub variance: Json<Vec<PayslipVariance>>,
    #[default]
    pub warnings: Json<Vec<String>>,
    #[default]
    pub delivery_status: String,
    pub delivered_at: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub employee: BelongsTo<Employee>,
    #[belongs_to]
    pub employment: BelongsTo<Employment>,
    #[belongs_to]
    pub payroll_run: BelongsTo<PayrollRun>,
}
