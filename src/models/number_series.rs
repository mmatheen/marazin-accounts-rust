use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "number_series")]
pub struct NumberSeries {
    pub id: u64,
    pub business_unit_id: u64,
    pub kind: String,
    pub prefix: String,
    #[default]
    pub next_number: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
