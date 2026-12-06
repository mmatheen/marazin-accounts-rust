use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::{abilities, accounts, colombo_today, cost_centres, locations, scoped, units};
use crate::access::{self, UnitAccess};
use crate::http::handlers::account_ledgers;
use crate::http::handlers::accounts::{self as accounts_api, EditAccount, NewAccount};
use crate::http::handlers::journal_entries::{self as journals_api, JournalFilters, NewJournal};
use crate::http::handlers::journal_entry_reversals::{self as reversals_api, NewReversal};
use crate::http::handlers::opening_balances::{self as opening_api, NewOpeningBalances};
use crate::http::handlers::period_closes::{self as periods_api, PeriodInput};
use crate::http::handlers::recurring_journals::{self as recurring_api, EditRecurringJournal, NewRecurringJournal};
use crate::http::handlers::tax_settings::{self as tax_api, EditTaxSetting};
use crate::http::handlers::trial_balances::ReportFilters;
use crate::http::handlers::year_end_closes;
use crate::models::{
    Account, Action, BusinessUnit, JournalEntry, LedgerPeriod, Module, RecurringJournal, TaxSetting, User,
};

pub async fn journals(
    Authenticated(user): Authenticated<User>,
    Query(mut filters): Query<JournalFilters>,
    session: Session,
) -> laravel::Result<Page> {
    filters.business_unit_id = scoped(&session, filters.business_unit_id);
    let Json(journals) = journals_api::index(Authenticated(user.clone()), Query(filters)).await?;
    Ok(inertia::render(
        "Accounting/Journals/Index",
        props! {
            journals,
            units => units().await?,
            locations => locations().await?,
            accounts => accounts().await?,
            cost_centres => cost_centres().await?,
            today => colombo_today()?,
            can => abilities(&user, Module::Ledger).await?,
        },
    ))
}

pub async fn store_journal(user: Authenticated<User>, input: Valid<NewJournal>) -> laravel::Result<Redirect> {
    let (_, Json(journal)) = journals_api::store(user, input).await?;
    inertia::flash("toast", "Journal saved and sent for approval.")?;
    Ok(Redirect::to(format!("/accounting/journals/{}", journal.id)))
}

pub async fn journal(Authenticated(user): Authenticated<User>, journal_entry: JournalEntry) -> laravel::Result<Page> {
    let Json(journal) = journals_api::show(Authenticated(user.clone()), journal_entry).await?;
    Ok(inertia::render(
        "Accounting/Journals/Show",
        props! {
            journal,
            units => units().await?,
            locations => locations().await?,
            accounts => accounts().await?,
            cost_centres => cost_centres().await?,
            today => colombo_today()?,
            can => abilities(&user, Module::Ledger).await?,
        },
    ))
}

pub async fn reverse_journal(
    user: Authenticated<User>,
    journal_entry: JournalEntry,
    input: Valid<NewReversal>,
) -> laravel::Result<Redirect> {
    let _ = reversals_api::store(user, journal_entry, input).await?;
    inertia::flash("toast", "Reversal sent for approval.")?;
    Ok(Redirect::back())
}

pub async fn recurring(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let Json(schedules) = recurring_api::index(Authenticated(user.clone())).await?;
    Ok(inertia::render(
        "Accounting/Journals/Recurring",
        props! {
            schedules,
            units => units().await?,
            locations => locations().await?,
            accounts => accounts().await?,
            cost_centres => cost_centres().await?,
            today => colombo_today()?,
            can => abilities(&user, Module::Ledger).await?,
        },
    ))
}

pub async fn store_recurring(
    user: Authenticated<User>,
    input: Valid<NewRecurringJournal>,
) -> laravel::Result<Redirect> {
    let _ = recurring_api::store(user, input).await?;
    inertia::flash("toast", "Recurring journal saved and sent for approval.")?;
    Ok(Redirect::back())
}

pub async fn update_recurring(
    user: Authenticated<User>,
    recurring_journal: RecurringJournal,
    input: Valid<EditRecurringJournal>,
) -> laravel::Result<Redirect> {
    let _ = recurring_api::update(user, recurring_journal, input).await?;
    inertia::flash("toast", "Recurring journal updated.")?;
    Ok(Redirect::back())
}

pub async fn accounts_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let Json(chart) = accounts_api::index(Authenticated(user.clone())).await?;
    Ok(inertia::render(
        "Accounting/Accounts/Index",
        props! {
            accounts => chart,
            units => units().await?,
            can => abilities(&user, Module::Ledger).await?,
        },
    ))
}

pub async fn store_account(user: Authenticated<User>, input: Valid<NewAccount>) -> laravel::Result<Redirect> {
    let (_, Json(account)) = accounts_api::store(user, input).await?;
    inertia::flash("toast", format!("Account {} added.", account.code))?;
    Ok(Redirect::back())
}

pub async fn update_account(
    user: Authenticated<User>,
    account: Account,
    input: Valid<EditAccount>,
) -> laravel::Result<Redirect> {
    let _ = accounts_api::update(user, account, input).await?;
    inertia::flash("toast", "Account updated.")?;
    Ok(Redirect::back())
}

pub async fn account(
    Authenticated(user): Authenticated<User>,
    account: Account,
    Query(mut filters): Query<ReportFilters>,
    session: Session,
) -> laravel::Result<Page> {
    filters.business_unit_id = scoped(&session, filters.business_unit_id);
    if filters.business_unit_id.is_none()
        && let UnitAccess::Only(ids) = access::units_for(&user, Module::Ledger, Action::View).await?
    {
        filters.business_unit_id = ids.first().copied();
    }
    let filter = (filters.business_unit_id, filters.from, filters.to, filters.basis);
    let Json(ledger) = account_ledgers::show(Authenticated(user.clone()), account, Query(filters)).await?;
    Ok(inertia::render(
        "Accounting/Accounts/Show",
        props! {
            ledger,
            filters => serde_json::json!({
                "business_unit_id": filter.0,
                "from": filter.1,
                "to": filter.2,
                "basis": filter.3,
            }),
            units => units().await?,
            can => abilities(&user, Module::Ledger).await?,
        },
    ))
}

/// Accounting settings: month and year closes, opening balances and the VAT / SSCL switches.
pub async fn settings(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let visible = access::units_for(&user, Module::Ledger, Action::View).await?;
    laravel::abort_if(visible.is_empty(), 403)?;

    let mut periods = LedgerPeriod::query().order_by(LedgerPeriod::starts_on.desc());
    let mut unit_query = BusinessUnit::query().order_by(BusinessUnit::id);
    if let UnitAccess::Only(ids) = visible {
        periods = periods.filter(LedgerPeriod::business_unit_id.is_in(ids.clone()));
        unit_query = unit_query.filter(BusinessUnit::id.is_in(ids));
    }

    let mut taxes: Vec<TaxSetting> = Vec::new();
    for unit in unit_query.get().await? {
        let Json(setting) = tax_api::show(Authenticated(user.clone()), unit).await?;
        taxes.push(setting);
    }

    Ok(inertia::render(
        "Settings/Accounting",
        props! {
            periods => periods.get().await?,
            taxes,
            units => units().await?,
            locations => locations().await?,
            accounts => accounts().await?,
            today => colombo_today()?,
            can => abilities(&user, Module::Ledger).await?,
        },
    ))
}

pub async fn close_period(user: Authenticated<User>, input: Valid<PeriodInput>) -> laravel::Result<Redirect> {
    let _ = periods_api::store(user, input).await?;
    inertia::flash("toast", "Month closed.")?;
    Ok(Redirect::back())
}

pub async fn reopen_period(user: Authenticated<User>, ledger_period: LedgerPeriod) -> laravel::Result<Redirect> {
    let _ = periods_api::destroy(user, ledger_period).await?;
    inertia::flash("toast", "Re-opening sent for approval.")?;
    Ok(Redirect::back())
}

pub async fn close_year(user: Authenticated<User>, input: Valid<PeriodInput>) -> laravel::Result<Redirect> {
    let _ = year_end_closes::store(user, input).await?;
    inertia::flash("toast", "Financial year closed.")?;
    Ok(Redirect::back())
}

pub async fn store_opening_balances(
    user: Authenticated<User>,
    input: Valid<NewOpeningBalances>,
) -> laravel::Result<Redirect> {
    let (_, Json(entry)) = opening_api::store(user, input).await?;
    inertia::flash(
        "toast",
        format!("Opening balances posted as {}.", entry.number.unwrap_or_default()),
    )?;
    Ok(Redirect::back())
}

pub async fn update_tax(
    user: Authenticated<User>,
    business_unit: BusinessUnit,
    input: Valid<EditTaxSetting>,
) -> laravel::Result<Redirect> {
    let _ = tax_api::update(user, business_unit, input).await?;
    inertia::flash("toast", "Tax settings saved.")?;
    Ok(Redirect::back())
}
