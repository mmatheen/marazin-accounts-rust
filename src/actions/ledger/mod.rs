//! The general ledger's posting interface. Every module (billing, purchases, banking, payroll,
//! Academy) writes to the books only through `post`, `reverse`, or the draft/publish pair here.

mod balances;
mod opening;
mod periods;
mod posting;
mod recurring;
mod shares;

pub use balances::{AccountBalance, BalanceFilter, LedgerLine, account_lines, trial_balance};
pub use opening::{OpeningLine, post_opening_balances};
pub use periods::{close_period, close_year, ensure_open, fiscal_year_start, reopen_period};
pub use posting::{AccountRef, ForeignAmount, Line, Posting, account_for, draft, post, publish, reverse};
pub use recurring::{RecurringDraft, create_recurring, run_due_journals};
pub use shares::proportional_lines;

use laravel::errors::Status;
use laravel::model::create;
use laravel::time::civil::Date;

use crate::models::CostCentre;

#[derive(Debug, thiserror::Error, Status)]
pub enum LedgerError {
    #[error("A journal entry needs at least two lines.")]
    #[status(422)]
    TooFewLines,

    #[error("Line {0} needs either a debit or a credit greater than zero, not both.")]
    #[status(422)]
    OneSidedLine(usize),

    #[error("Debits ({debits}) and credits ({credits}) do not balance.")]
    #[status(422)]
    Unbalanced { debits: i64, credits: i64 },

    #[error("No account is mapped to `{key}` for unit {business_unit_id}.")]
    #[status(422)]
    UnmappedKey { key: String, business_unit_id: u64 },

    #[error("Account {0} does not exist, is inactive, or belongs to another unit.")]
    #[status(422)]
    UnusableAccount(u64),

    #[error("Location {0} does not exist.")]
    #[status(422)]
    UnknownLocation(u64),

    #[error("The period starting {0} is closed.")]
    #[status(422)]
    PeriodClosed(Date),

    #[error("Only posted entries can be reversed.")]
    #[status(422)]
    NotPosted,

    #[error("This entry is already posted.")]
    #[status(422)]
    AlreadyPosted,
}

/// Finds or creates the cost centre that tags ledger lines for another module's record,
/// such as `("batch", batch_id)` or `("project", project_id)`.
pub async fn cost_centre_for(
    business_unit_id: u64,
    kind: &str,
    reference_id: u64,
    name: &str,
) -> laravel::Result<CostCentre> {
    CostCentre::first_or_create(
        CostCentre::business_unit_id.eq(business_unit_id)
            & CostCentre::reference_type.eq(kind)
            & CostCentre::reference_id.eq(reference_id),
        create!(CostCentre { kind, name, .. }),
    )
    .await
}
