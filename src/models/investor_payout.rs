use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::InvestorAgreement;

#[model]
pub struct InvestorPayout {
    pub id: u64,
    pub investor_agreement_id: u64,
    pub paid_on: Date,
    pub amount: Decimal,
    pub reference: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub investor_agreement: BelongsTo<InvestorAgreement>,
}
