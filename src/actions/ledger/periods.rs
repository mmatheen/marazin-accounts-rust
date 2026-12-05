use laravel::model::{create, update};
use laravel::time::civil::Date;

use super::LedgerError;
use crate::models::LedgerPeriod;

/// Marazin's financial year starts in April. Assumption until the Head of Finance confirms...
const FISCAL_YEAR_START_MONTH: i8 = 4;

pub async fn ensure_open(business_unit_id: u64, date: Date) -> laravel::Result<()> {
    let starts_on = date.first_of_month();

    let closed = LedgerPeriod::query()
        .filter(LedgerPeriod::business_unit_id.eq(business_unit_id))
        .filter(LedgerPeriod::starts_on.eq(starts_on))
        .filter(LedgerPeriod::closed_at.is_not_null())
        .exists()
        .await?;

    if closed {
        return Err(LedgerError::PeriodClosed(starts_on).into());
    }

    Ok(())
}

pub async fn close_period(
    business_unit_id: u64,
    month: Date,
    closed_by_id: Option<u64>,
) -> laravel::Result<LedgerPeriod> {
    let mut period = period(business_unit_id, month).await?;

    if !period.is_closed() {
        update!(period {
            closed_at: laravel::now(),
            closed_by_id,
        })
        .await?;
    }

    Ok(period)
}

/// Reopens a closed month. Callers must have the reopening approved first.
pub async fn reopen_period(business_unit_id: u64, month: Date) -> laravel::Result<LedgerPeriod> {
    let mut period = period(business_unit_id, month).await?;

    update!(period {
        closed_at: None::<laravel::time::Timestamp>,
        closed_by_id: None::<u64>,
    })
    .await?;

    Ok(period)
}

/// Closes all twelve months of the financial year containing `date`. Profit is carried into
/// retained earnings by the reports rather than by a closing entry, so cash and accrual books
/// stay consistent...
pub async fn close_year(
    business_unit_id: u64,
    date: Date,
    closed_by_id: Option<u64>,
) -> laravel::Result<Vec<LedgerPeriod>> {
    let mut month = fiscal_year_start(date);
    let mut periods = Vec::with_capacity(12);

    for _ in 0..12 {
        periods.push(close_period(business_unit_id, month, closed_by_id).await?);
        month = month.last_of_month().tomorrow()?;
    }

    Ok(periods)
}

pub fn fiscal_year_start(date: Date) -> Date {
    let year = if date.month() >= FISCAL_YEAR_START_MONTH {
        date.year()
    } else {
        date.year() - 1
    };

    Date::constant(year, FISCAL_YEAR_START_MONTH, 1)
}

async fn period(business_unit_id: u64, month: Date) -> laravel::Result<LedgerPeriod> {
    LedgerPeriod::first_or_create(
        LedgerPeriod::business_unit_id.eq(business_unit_id) & LedgerPeriod::starts_on.eq(month.first_of_month()),
        create!(LedgerPeriod { .. }),
    )
    .await
}
