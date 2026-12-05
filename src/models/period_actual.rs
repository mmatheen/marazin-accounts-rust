use laravel::db::Condition;
use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::BusinessUnit;

/// What a budget, an investor agreement or an actual figure is about...
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ScopeType {
    Unit,
    Course,
    Batch,
    Project,
    Product,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Metric {
    Revenue,
    Expenses,
    NetProfitCash,
    NetProfitAccrual,
    Collections,
    Leads,
    Students,
    FirstPayments,
}

impl Metric {
    pub const ALL: [Metric; 8] = [
        Metric::Revenue,
        Metric::Expenses,
        Metric::NetProfitCash,
        Metric::NetProfitAccrual,
        Metric::Collections,
        Metric::Leads,
        Metric::Students,
        Metric::FirstPayments,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Metric::Revenue => "Revenue",
            Metric::Expenses => "Expenses",
            Metric::NetProfitCash => "Net profit (cash)",
            Metric::NetProfitAccrual => "Net profit (accrual)",
            Metric::Collections => "Collections",
            Metric::Leads => "Leads",
            Metric::Students => "Students",
            Metric::FirstPayments => "First payments",
        }
    }

    pub fn is_money(self) -> bool {
        !matches!(self, Metric::Leads | Metric::Students | Metric::FirstPayments)
    }

    /// Spending under budget is good; for every other metric, more is better.
    pub fn is_cost(self) -> bool {
        self == Metric::Expenses
    }
}

/// One month's figure for a scope. Filled by hand while Zoho is the book of record,
/// and later written by the ledger and Academy modules...
#[model]
pub struct PeriodActual {
    pub id: u64,
    pub business_unit_id: u64,
    pub scope_type: ScopeType,
    pub scope_id: u64,
    pub period: Date,
    pub metric: Metric,
    pub amount: Decimal,
    #[default]
    pub source: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub business_unit: BelongsTo<BusinessUnit>,
}

impl PeriodActual {
    pub fn for_scope(scope_type: ScopeType, scope_id: u64) -> Condition {
        PeriodActual::scope_type.eq(scope_type) & PeriodActual::scope_id.eq(scope_id)
    }
}

/// The first day of the month a date falls in, the key every period column uses.
pub fn month_of(date: Date) -> Date {
    date.first_of_month()
}
