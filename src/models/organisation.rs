use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

#[model]
pub struct BusinessUnit {
    pub id: u64,
    pub code: String,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub locations: HasMany<Location>,
}

#[model]
pub struct Location {
    pub id: u64,
    pub business_unit_id: Option<u64>,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub business_unit: BelongsTo<Option<BusinessUnit>>,
}
