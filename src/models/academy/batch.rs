use laravel::model::model;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

#[model(table = "academy_batches")]
pub struct Batch {
    pub id: u64,
    pub course_id: u64,
    pub code: String,
    pub location_id: u64,
    pub starts_on: Date,
    pub ends_on: Date,
    pub revenue_months: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
