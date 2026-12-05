use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use super::{ApprovalStatus, Employee};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum HolidayKind {
    Public,
    Bank,
    Poya,
    Mercantile,
}

#[model]
pub struct Holiday {
    pub id: u64,
    pub date: Date,
    pub name: String,
    pub kind: HolidayKind,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

#[model]
pub struct LeaveType {
    pub id: u64,
    pub code: String,
    pub name: String,
    #[default]
    pub is_paid: bool,
    #[default]
    pub default_days: Decimal,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

#[model]
pub struct LeaveEntitlement {
    pub id: u64,
    pub employee_id: u64,
    pub leave_type_id: u64,
    pub year: i32,
    pub days: Decimal,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub leave_type: BelongsTo<LeaveType>,
}

#[model]
pub struct LeaveRequest {
    pub id: u64,
    pub employee_id: u64,
    pub leave_type_id: u64,
    pub starts_on: Date,
    pub ends_on: Date,
    pub days: Decimal,
    pub reason: String,
    #[default]
    pub status: ApprovalStatus,
    pub requested_by: Option<u64>,
    pub approval_request_id: Option<u64>,
    pub decided_at: Option<Timestamp>,
    pub rejection_reason: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub employee: BelongsTo<Employee>,
    #[belongs_to]
    pub leave_type: BelongsTo<LeaveType>,
}

impl LeaveRequest {
    pub fn covers(&self, date: Date) -> bool {
        date >= self.starts_on && date <= self.ends_on
    }
}
