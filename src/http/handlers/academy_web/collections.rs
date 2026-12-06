use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;

use super::{bank_accounts, colleagues};
use crate::http::handlers::academy::cash_deposits::{self as deposits_api, NewDeposit};
use crate::http::handlers::academy::cash_handover_acknowledgements as acknowledgements_api;
use crate::http::handlers::academy::cash_handovers::{self as handovers_api, HandOver};
use crate::http::handlers::academy::outstanding_reports::{self as outstanding_api, Grouping, OutstandingFilters};
use crate::http::handlers::academy::payments::{self as payments_api, PaymentFilters};
use crate::http::handlers::academy::uncollectable_reports as uncollectable_api;
use crate::models::User;
use crate::models::academy::{CashHandover, CustodyStatus, Payment, PaymentMethod};

#[laravel::query]
pub struct CollectionFilters {
    from: Option<Date>,
    to: Option<Date>,
    method: Option<PaymentMethod>,
    group: Option<Grouping>,
}

/// Fee collections: receipts, what's due and overdue, onsite cash from the desk to the bank (spec 5.3), and
/// balances written off as uncollectable after a dropout.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<CollectionFilters>,
) -> laravel::Result<Page> {
    let group = filters.group.unwrap_or_default();
    let receipts = PaymentFilters {
        from: filters.from,
        to: filters.to,
        method: filters.method,
        ..PaymentFilters::default()
    };
    let Json(payments) = payments_api::index(Authenticated(user.clone()), Query(receipts)).await?;
    let Json(outstanding) = outstanding_api::index(
        Authenticated(user.clone()),
        Query(OutstandingFilters { group: Some(group) }),
    )
    .await?;
    let Json(uncollectable) = uncollectable_api::index(Authenticated(user.clone())).await?;
    let Json(handovers) = handovers_api::index(Authenticated(user.clone())).await?;
    let cash_with_me = Payment::query()
        .filter(Payment::method.eq(PaymentMethod::Cash))
        .filter(Payment::custody_status.eq(CustodyStatus::WithAdmin))
        .filter(Payment::recorded_by.eq(user.id))
        .order_by(Payment::received_on.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Academy/Collections/Index",
        props! {
            payments,
            outstanding,
            group,
            uncollectable,
            handovers,
            cash_with_me,
            colleagues => colleagues(&user).await?,
            bank_accounts => bank_accounts().await?,
            me => user.id,
        },
    ))
}

pub async fn store_handover(user: Authenticated<User>, input: Valid<HandOver>) -> laravel::Result<Redirect> {
    let _ = handovers_api::store(user, input).await?;
    inertia::flash(
        "toast",
        "Cash handed over. It waits for the receiver to acknowledge it.",
    )?;

    Ok(Redirect::back())
}

pub async fn store_acknowledgement(
    user: Authenticated<User>,
    cash_handover: CashHandover,
) -> laravel::Result<Redirect> {
    let _ = acknowledgements_api::store(user, cash_handover).await?;
    inertia::flash("toast", "Cash received.")?;

    Ok(Redirect::back())
}

pub async fn store_deposit(
    user: Authenticated<User>,
    cash_handover: CashHandover,
    input: Valid<NewDeposit>,
) -> laravel::Result<Redirect> {
    let _ = deposits_api::store(user, cash_handover, input).await?;
    inertia::flash("toast", "Deposit recorded.")?;

    Ok(Redirect::back())
}
