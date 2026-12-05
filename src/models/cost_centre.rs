use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct CostCentre {
    pub id: u64,
    pub business_unit_id: u64,
    pub kind: String,
    pub name: String,
    pub reference_type: Option<String>,
    pub reference_id: Option<u64>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
