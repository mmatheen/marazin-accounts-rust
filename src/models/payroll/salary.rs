use laravel::db::Json;
use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use super::{ApprovalStatus, Employment};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ComponentKind {
    Earning,
    Deduction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Variability {
    Fixed,
    Variable,
}

/// A configurable earning or deduction with the flags from spec 4.2.
#[model]
pub struct SalaryComponent {
    pub id: u64,
    pub code: String,
    pub name: String,
    pub kind: ComponentKind,
    #[default]
    pub epf_etf_liable: bool,
    #[default]
    pub apit_taxable: bool,
    #[default]
    pub variability: Variability,
    #[default]
    pub prorated_by_attendance: bool,
    #[default]
    pub in_rate_base: bool,
    #[default]
    pub regular: bool,
    #[default]
    pub is_active: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

#[laravel::input]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PayLine {
    #[validate(required, max_length(32))]
    pub component: String,
    #[validate(required, min_value(0))]
    pub amount: Decimal,
}

/// A salary structure for one employment from a date. Only approved revisions are paid, and the history stays (spec 4.2).
#[model]
pub struct SalaryRevision {
    pub id: u64,
    pub employment_id: u64,
    pub effective_from: Date,
    pub lines: Json<Vec<PayLine>>,
    pub reason: String,
    #[default]
    pub status: ApprovalStatus,
    pub requested_by: Option<u64>,
    pub approval_request_id: Option<u64>,
    pub decided_at: Option<Timestamp>,
    pub rejection_reason: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub employment: BelongsTo<Employment>,
}

impl SalaryRevision {
    /// The approved revision in force on `date` for each employment.
    pub async fn in_force(employment_id: u64, date: Date) -> laravel::Result<Option<SalaryRevision>> {
        SalaryRevision::query()
            .filter(SalaryRevision::employment_id.eq(employment_id))
            .filter(SalaryRevision::status.eq(ApprovalStatus::Approved))
            .filter(SalaryRevision::effective_from.le(date))
            .order_by(SalaryRevision::effective_from.desc())
            .order_by(SalaryRevision::id.desc())
            .first()
            .await
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ApitBand {
    pub up_to: Option<Decimal>,
    pub rate: Decimal,
}

/// Effective-dated EPF, ETF and APIT rates, so a budget change is a settings update (spec 4.2).
#[model]
pub struct StatutoryRateSet {
    pub id: u64,
    pub effective_from: Date,
    pub label: String,
    pub epf_employee: Decimal,
    pub epf_employer: Decimal,
    pub etf_employer: Decimal,
    pub apit_bands: Json<Vec<ApitBand>>,
    #[default]
    pub rounding: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
