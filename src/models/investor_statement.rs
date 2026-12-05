use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::InvestorAgreement;
use crate::support::profit_share::Balances;

#[model]
pub struct InvestorStatement {
    pub id: u64,
    pub investor_agreement_id: u64,
    pub period: Date,
    pub revenue: Option<Decimal>,
    pub expenses: Option<Decimal>,
    pub scope_profit: Decimal,
    pub loss_brought_forward: Decimal,
    pub profit_base: Decimal,
    pub share_amount: Decimal,
    pub advance_recovered: Decimal,
    pub minimum_top_up: Decimal,
    pub payout_due: Decimal,
    pub loss_carried_forward: Decimal,
    pub advance_outstanding: Decimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub investor_agreement: BelongsTo<InvestorAgreement>,
}

impl InvestorStatement {
    pub fn closing(&self) -> Balances {
        Balances {
            loss_carried_forward: self.loss_carried_forward.clone(),
            advance_outstanding: self.advance_outstanding.clone(),
        }
    }
}
