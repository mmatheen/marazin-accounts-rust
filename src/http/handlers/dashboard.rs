use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::access;
use crate::approvals;
use crate::http::handlers::{owner_dashboard, selected_unit};
use crate::models::payroll::{Employment, PayrollRun, RunKind};
use crate::models::{Action, BusinessUnit, Module, User};

#[derive(Serialize)]
struct UnitPayroll {
    business_unit_id: u64,
    current: Option<PayrollRun>,
    previous: Option<PayrollRun>,
}

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let month: Date = laravel::time::today().first_of_month();
    let previous_month = month.yesterday()?.first_of_month();
    let waiting = approvals::awaiting(&user).await?.len();

    let payroll_access = access::units_for(&user, Module::Payroll, Action::View).await?;
    let selected = selected_unit::current(&session);
    let units: Vec<u64> = BusinessUnit::query()
        .order_by(BusinessUnit::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|unit| unit.id)
        .filter(|id| payroll_access.includes(*id) && selected.is_none_or(|chosen| chosen == *id))
        .collect();

    let runs = PayrollRun::query()
        .filter(PayrollRun::business_unit_id.is_in(&units))
        .filter(PayrollRun::kind.eq(RunKind::Regular))
        .filter(PayrollRun::period.is_in([month, previous_month]))
        .get()
        .await?;
    let run_for = |unit: u64, period: Date| {
        runs.iter()
            .find(|run| run.business_unit_id == unit && run.period == period)
            .cloned()
    };
    let payroll: Vec<UnitPayroll> = units
        .iter()
        .map(|&unit| UnitPayroll {
            business_unit_id: unit,
            current: run_for(unit, month),
            previous: run_for(unit, previous_month),
        })
        .collect();

    let mut people: Vec<u64> = Employment::query()
        .filter(Employment::business_unit_id.is_in(&units))
        .filter(Employment::starts_on.le(laravel::time::today()))
        .filter(Employment::ends_on.is_null() | Employment::ends_on.ge(month))
        .get()
        .await?
        .into_iter()
        .map(|employment| employment.employee_id)
        .collect();
    people.sort_unstable();
    people.dedup();

    let finance = if access::units_for(&user, Module::Reports, Action::View)
        .await?
        .is_empty()
    {
        None
    } else {
        Some(owner_dashboard::for_user(&user).await?)
    };

    Ok(inertia::render(
        "Dashboard",
        props! {
            "name" => &user.name,
            month,
            previous_month,
            waiting,
            payroll,
            people => people.len(),
            finance,
        },
    ))
}
