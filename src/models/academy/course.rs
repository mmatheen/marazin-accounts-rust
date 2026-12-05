use laravel::db::Json;
use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum FeeKind {
    Course,
    Registration,
    Exam,
    Certificate,
    Materials,
}

#[laravel::input]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CourseFee {
    pub kind: FeeKind,
    #[validate(required, max_length(255))]
    pub label: String,
    #[validate(min_value(0))]
    pub amount_cents: i64,
    #[serde(default)]
    pub pass_through: bool,
}

#[laravel::input]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanStep {
    #[validate(min_value(1))]
    pub amount_cents: i64,
    #[validate(min_value(0), max_value(60))]
    pub months_after_start: i32,
}

#[model(table = "academy_courses")]
pub struct Course {
    pub id: u64,
    pub code: String,
    pub name: String,
    pub duration_months: i32,
    pub fees: Json<Vec<CourseFee>>,
    pub default_plan: Json<Vec<PlanStep>>,
    #[default]
    pub active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Course {
    pub fn fee_total(&self) -> i64 {
        self.fees.iter().map(|fee| fee.amount_cents).sum()
    }
}
