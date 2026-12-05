use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EnrolmentStatus {
    Active,
    Dropped,
    Transferred,
    Completed,
}

#[model(table = "academy_enrolments")]
pub struct Enrolment {
    pub id: u64,
    pub student_id: u64,
    pub batch_id: u64,
    pub sales_agent_id: Option<u64>,
    pub enrolled_on: Date,
    #[default]
    pub status: EnrolmentStatus,
    pub dropped_on: Option<Date>,
    pub drop_reason: Option<String>,
    #[default]
    pub uncollectable_cents: i64,
    pub transferred_from_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Enrolment {
    pub fn is_active(&self) -> bool {
        self.status == EnrolmentStatus::Active
    }
}
