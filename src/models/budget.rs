use laravel::auth::policy;
use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::access;
use crate::models::{Action, BudgetLine, BusinessUnit, Module, ScopeType, User};

#[model]
pub struct Budget {
    pub id: u64,
    pub name: String,
    pub business_unit_id: u64,
    pub scope_type: ScopeType,
    pub scope_id: u64,
    pub scope_name: String,
    pub starts_on: Date,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub business_unit: BelongsTo<BusinessUnit>,
    #[has_many]
    pub lines: HasMany<BudgetLine>,
}

pub struct BudgetPolicy;

#[policy]
impl BudgetPolicy {
    pub async fn view(user: &User, budget: &Budget) -> laravel::Result<bool> {
        access::allows(user, Module::Reports, Action::View, Some(budget.business_unit_id)).await
    }

    pub async fn edit(user: &User, budget: &Budget) -> laravel::Result<bool> {
        access::allows(user, Module::Ledger, Action::Edit, Some(budget.business_unit_id)).await
    }
}
