use std::collections::{BTreeMap, BTreeSet};

use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::payroll::{ApprovalStatus, Employee, Holiday, LeaveEntitlement, LeaveRequest, LeaveType};
use crate::support::payroll::dates::each_day;
use crate::support::payroll::money::zero;

/// Approved leave that falls in an attendance window, as the engine needs it.
#[derive(Debug, Default)]
pub struct LeaveInWindow {
    /// Paid leave taken per leave type code.
    pub taken: BTreeMap<String, Decimal>,
    /// Paid leave available per leave type code before the window.
    pub available: BTreeMap<String, Decimal>,
    /// Days of approved no-pay leave.
    pub unpaid_days: Decimal,
}

#[derive(Debug, Serialize)]
pub struct Balance {
    pub leave_type: String,
    pub name: String,
    pub entitlement: Decimal,
    pub taken: Decimal,
    pub available: Decimal,
}

/// GUESS(input 10): the leave year is the calendar year, with no carry-forward until the leave policy is known.
pub async fn in_window(employee: &Employee, from: Date, to: Date) -> laravel::Result<LeaveInWindow> {
    let types = LeaveType::all().await?;
    let year_start = Date::new(from.year(), 1, 1)?;
    let requests = approved_requests(employee.id, year_start, to).await?;
    let holidays = holidays_between(year_start, to).await?;
    let entitlements = entitlements(employee.id, from.year()).await?;

    let mut window = LeaveInWindow {
        unpaid_days: zero(),
        ..Default::default()
    };

    for leave_type in &types {
        let of_type = requests.iter().filter(|r| r.leave_type_id == leave_type.id);
        let before: Decimal = of_type
            .clone()
            .filter_map(|r| {
                from.yesterday()
                    .ok()
                    .map(|end| chargeable_days(r, year_start, end, employee, &holidays))
            })
            .sum();
        let during: Decimal = of_type.map(|r| chargeable_days(r, from, to, employee, &holidays)).sum();

        if !leave_type.is_paid {
            window.unpaid_days = window.unpaid_days.clone() + during;
            continue;
        }

        let entitled = entitlements
            .get(&leave_type.id)
            .cloned()
            .unwrap_or_else(|| leave_type.default_days.clone());
        window.available.insert(leave_type.code.clone(), entitled - before);
        if !during.is_zero() {
            window.taken.insert(leave_type.code.clone(), during);
        }
    }

    Ok(window)
}

/// Each paid leave type's entitlement, approved leave and balance for a calendar year (for the leave balance report).
pub async fn balances(employee: &Employee, year: i16) -> laravel::Result<Vec<Balance>> {
    let types = LeaveType::all().await?;
    let year_start = Date::new(year, 1, 1)?;
    let year_end = Date::new(year, 12, 31)?;
    let requests = approved_requests(employee.id, year_start, year_end).await?;
    let holidays = holidays_between(year_start, year_end).await?;
    let entitlements = entitlements(employee.id, year).await?;

    Ok(types
        .into_iter()
        .filter(|leave_type| leave_type.is_paid)
        .map(|leave_type| {
            let entitlement = entitlements
                .get(&leave_type.id)
                .cloned()
                .unwrap_or_else(|| leave_type.default_days.clone());
            let taken: Decimal = requests
                .iter()
                .filter(|r| r.leave_type_id == leave_type.id)
                .map(|r| chargeable_days(r, year_start, year_end, employee, &holidays))
                .sum();
            Balance {
                leave_type: leave_type.code,
                name: leave_type.name,
                available: entitlement.clone() - taken.clone(),
                entitlement,
                taken,
            }
        })
        .collect())
}

pub async fn holidays_between(from: Date, to: Date) -> laravel::Result<BTreeSet<Date>> {
    Ok(Holiday::query()
        .filter(Holiday::date.between(from, to))
        .pluck(Holiday::date)
        .await?
        .into_iter()
        .collect())
}

/// Days of `request` that fall between `from` and `to`. A request wholly inside counts its own `days` (which may be a
/// half day); otherwise the working days in the overlap are counted, never more than the request's days.
fn chargeable_days(
    request: &LeaveRequest,
    from: Date,
    to: Date,
    employee: &Employee,
    holidays: &BTreeSet<Date>,
) -> Decimal {
    if request.starts_on >= from && request.ends_on <= to {
        return request.days.clone();
    }
    let start = request.starts_on.max(from);
    let end = request.ends_on.min(to);
    if start > end {
        return zero();
    }
    let working = each_day(start, end)
        .filter(|day| !employee.is_off_day(*day) && !holidays.contains(day))
        .count();
    let working = Decimal::from(working);
    if working > request.days {
        request.days.clone()
    } else {
        working
    }
}

async fn approved_requests(employee_id: u64, from: Date, to: Date) -> laravel::Result<Vec<LeaveRequest>> {
    LeaveRequest::query()
        .filter(LeaveRequest::employee_id.eq(employee_id))
        .filter(LeaveRequest::status.eq(ApprovalStatus::Approved))
        .filter(LeaveRequest::starts_on.le(to) & LeaveRequest::ends_on.ge(from))
        .get()
        .await
}

async fn entitlements(employee_id: u64, year: i16) -> laravel::Result<BTreeMap<u64, Decimal>> {
    Ok(LeaveEntitlement::query()
        .filter(LeaveEntitlement::employee_id.eq(employee_id))
        .filter(LeaveEntitlement::year.eq(i32::from(year)))
        .get()
        .await?
        .into_iter()
        .map(|e| (e.leave_type_id, e.days))
        .collect())
}
