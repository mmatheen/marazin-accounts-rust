use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, HasMany, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::access;
use crate::models::{
    Action, BusinessUnit, Investor, InvestorPayout, InvestorStatement, Metric, Module, ScopeType, User,
};
use crate::support::profit_share::{MinimumPayout, Terms};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PayoutFrequency {
    Monthly,
    Quarterly,
    HalfYearly,
    Yearly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ProfitBasis {
    Cash,
    Accrual,
}

impl ProfitBasis {
    pub fn metric(self) -> Metric {
        match self {
            ProfitBasis::Cash => Metric::NetProfitCash,
            ProfitBasis::Accrual => Metric::NetProfitAccrual,
        }
    }
}

#[model]
pub struct InvestorAgreement {
    pub id: u64,
    pub investor_id: u64,
    pub reference: String,
    pub business_unit_id: u64,
    pub scope_type: ScopeType,
    pub scope_id: u64,
    pub scope_name: String,
    pub amount: Decimal,
    pub profit_share_percent: Decimal,
    pub starts_on: Date,
    pub ends_on: Option<Date>,
    pub payout_frequency: PayoutFrequency,
    pub profit_basis: ProfitBasis,
    #[default]
    pub minimum_payout: MinimumPayout,
    #[default]
    pub minimum_payout_amount: Decimal,
    #[default]
    pub carries_losses_forward: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub investor: BelongsTo<Investor>,
    #[belongs_to]
    pub business_unit: BelongsTo<BusinessUnit>,
    #[has_many]
    pub statements: HasMany<InvestorStatement>,
    #[has_many]
    pub payouts: HasMany<InvestorPayout>,
}

impl InvestorAgreement {
    pub fn terms(&self) -> Terms {
        Terms {
            share_percent: self.profit_share_percent.clone(),
            minimum: self.minimum_payout,
            minimum_amount: self.minimum_payout_amount.clone(),
            carries_losses_forward: self.carries_losses_forward,
        }
    }

    pub fn is_active_in(&self, period: Date) -> bool {
        let last_day = period.last_of_month();
        self.starts_on <= last_day && self.ends_on.is_none_or(|ends| ends >= period)
    }
}

pub struct InvestorAgreementPolicy;

#[policy]
impl InvestorAgreementPolicy {
    /// Investors see only their own agreements, whatever roles they hold; staff need
    /// investor permissions in the agreement's unit.
    pub async fn view(user: &User, agreement: &InvestorAgreement) -> laravel::Result<Access> {
        if let Some(investor) = Investor::for_user(user).await? {
            return Ok(if investor.id == agreement.investor_id {
                Access::allow()
            } else {
                Access::deny_as_not_found()
            });
        }

        Ok(
            access::allows(user, Module::Investors, Action::View, Some(agreement.business_unit_id))
                .await?
                .into(),
        )
    }

    pub async fn edit(user: &User, agreement: &InvestorAgreement) -> laravel::Result<bool> {
        if Investor::for_user(user).await?.is_some() {
            return Ok(false);
        }

        access::allows(user, Module::Investors, Action::Edit, Some(agreement.business_unit_id)).await
    }
}
