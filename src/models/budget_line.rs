use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::{Budget, Metric};

#[model]
pub struct BudgetLine {
    pub id: u64,
    pub budget_id: u64,
    pub period: Date,
    pub metric: Metric,
    pub amount: Decimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub budget: BelongsTo<Budget>,
}
