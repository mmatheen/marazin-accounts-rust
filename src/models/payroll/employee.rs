use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, Time};
use serde::{Deserialize, Serialize};

use super::{LeaveRequest, SalaryRevision, StaffLoan};
use crate::models::BusinessUnit;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EmployeeType {
    Permanent,
    Probation,
    Contract,
    Intern,
    StaffMentor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PayslipChannel {
    Email,
    Whatsapp,
    Both,
}

#[model]
pub struct Employee {
    pub id: u64,
    pub employee_no: String,
    pub full_name: String,
    pub name_with_initials: Option<String>,
    pub nic: String,
    pub epf_number: Option<String>,
    pub bank_name: Option<String>,
    pub bank_code: Option<String>,
    pub branch_code: Option<String>,
    pub account_number: Option<String>,
    pub email: Option<String>,
    pub whatsapp_number: Option<String>,
    #[default]
    pub payslip_channel: PayslipChannel,
    #[default]
    pub employee_type: EmployeeType,
    pub joined_on: Date,
    pub resigned_on: Option<Date>,
    pub last_working_day: Option<Date>,
    pub attendance_device_user_id: Option<String>,
    #[default]
    pub shift_start: Time,
    #[default]
    pub shift_end: Time,
    #[default]
    pub grace_minutes: i32,
    #[default]
    pub half_day_after_minutes: i32,
    #[default]
    pub ot_after_minutes: i32,
    /// ISO weekdays (1 = Monday ... 7 = Sunday) that are off.
    #[default]
    pub weekly_off_days: Json<Vec<i8>>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[has_many]
    pub employments: HasMany<Employment>,
    #[has_many]
    pub leave_requests: HasMany<LeaveRequest>,
    #[has_many]
    pub staff_loans: HasMany<StaffLoan>,
}

impl Employee {
    pub fn display_name(&self) -> &str {
        self.name_with_initials.as_deref().unwrap_or(&self.full_name)
    }

    pub fn is_off_day(&self, date: Date) -> bool {
        let weekday = date.weekday().to_monday_one_offset();
        self.weekly_off_days.0.contains(&weekday)
    }

    pub fn is_employed_on(&self, date: Date) -> bool {
        date >= self.joined_on && self.last_working_day.is_none_or(|last| date <= last)
    }
}

/// How a day's pay is worked out for no-pay deductions: a fixed day count such as `30`, or `working_days`.
pub type NoPayDivisor = String;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum LateRule {
    None,
    PerMinuteOfBasic,
    FlatPerMinute,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OtRule {
    NotEligible,
    MultipleOfHourly,
    FixedHourly,
}

/// One person's employment in one business unit, with its own salary and pay rules (spec 4.1).
#[model]
pub struct Employment {
    pub id: u64,
    pub employee_id: u64,
    pub business_unit_id: u64,
    pub designation: String,
    pub department: Option<String>,
    pub location: Option<String>,
    pub starts_on: Date,
    pub ends_on: Option<Date>,
    #[default]
    pub no_pay_divisor: NoPayDivisor,
    #[default]
    pub late_rule: LateRule,
    pub late_rate: Option<Decimal>,
    #[default]
    pub ot_rule: OtRule,
    pub ot_rate: Option<Decimal>,
    #[default]
    pub hours_per_day: Decimal,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub employee: BelongsTo<Employee>,
    #[belongs_to]
    pub business_unit: BelongsTo<BusinessUnit>,
    #[has_many]
    pub salary_revisions: HasMany<SalaryRevision>,
}

impl Employment {
    pub fn is_active_on(&self, date: Date) -> bool {
        date >= self.starts_on && self.ends_on.is_none_or(|end| date <= end)
    }
}

#[factory(Employee)]
pub struct EmployeeFactory;

impl EmployeeFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Employee> {
        create!(Employee {
            employee_no: format!("EMP-{}", fake.unique().alphanumeric(6)),
            full_name: fake.name(),
            nic: format!("{}", fake.unique().number(199_000_000_000_i64..=200_999_999_999)),
            epf_number: format!("{}", fake.number(1000_i64..=9999)),
            bank_name: "Commercial Bank",
            bank_code: "7056",
            branch_code: "001",
            account_number: format!("{}", fake.number(1_000_000_000_i64..=9_999_999_999)),
            email: fake.unique().email(),
            joined_on: laravel::time::civil::date(2024, 1, 1),
        })
    }
}
