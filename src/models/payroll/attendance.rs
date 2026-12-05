use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, DateTime, Time};
use serde::{Deserialize, Serialize};

use super::{ApprovalStatus, Employee};

#[model]
pub struct AttendanceImport {
    pub id: u64,
    pub file_name: String,
    pub format: String,
    #[default]
    pub punch_count: i32,
    #[default]
    pub unmapped_count: i32,
    #[default]
    pub unmapped_device_ids: Json<Vec<String>>,
    pub imported_by: Option<u64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

#[model]
pub struct AttendancePunch {
    pub id: u64,
    pub attendance_import_id: u64,
    pub device_user_id: String,
    pub employee_id: Option<u64>,
    pub punched_at: DateTime,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DayStatus {
    Present,
    HalfDay,
    Absent,
    Leave,
    Holiday,
    Off,
}

/// One employee's attendance for one day, from the fingerprint machine or a manual entry (spec 4.3).
#[model]
pub struct AttendanceDay {
    pub id: u64,
    pub employee_id: u64,
    pub date: Date,
    pub status: DayStatus,
    pub first_in: Option<Time>,
    pub last_out: Option<Time>,
    #[default]
    pub late_minutes: i32,
    #[default]
    pub ot_minutes: i32,
    /// Why the day needs a look before payroll: `missed_punch`, `late` or `absent`.
    pub exception: Option<String>,
    #[default]
    pub source: String,
    #[default]
    pub approval_status: ApprovalStatus,
    pub reason: Option<String>,
    pub edited_by: Option<u64>,
    pub approval_request_id: Option<u64>,
    pub decided_at: Option<Timestamp>,
    pub rejection_reason: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub employee: BelongsTo<Employee>,
}

#[factory(AttendanceDay)]
pub struct AttendanceDayFactory;

impl AttendanceDayFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<AttendanceDay> {
        create!(AttendanceDay {
            employee: Employee::factory(),
            date: laravel::time::civil::date(2026, 11, 2),
            status: DayStatus::Present,
        })
    }
}
