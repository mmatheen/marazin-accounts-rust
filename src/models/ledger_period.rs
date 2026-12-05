use laravel::model::model;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

#[model]
pub struct LedgerPeriod {
    pub id: u64,
    pub business_unit_id: u64,
    pub starts_on: Date,
    pub closed_at: Option<Timestamp>,
    pub closed_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl LedgerPeriod {
    pub fn is_closed(&self) -> bool {
        self.closed_at.is_some()
    }
}
