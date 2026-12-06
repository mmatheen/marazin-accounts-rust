use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::bank_accounts;
use crate::http::handlers::academy::commission_payments::{self as payments_api, PayCommission};
use crate::http::handlers::academy::commission_payout_approvals::{self as approvals_api, CommissionApproval};
use crate::http::handlers::academy::commission_payouts::{self as commissions_api, CalculateCommission};
use crate::http::handlers::academy::sales_agents::{self as api, NewSalesAgent};
use crate::http::handlers::academy::sales_targets::{self as targets_api, SetTarget, TargetFilters};
use crate::models::User;
use crate::models::academy::CommissionPayout;

/// Sales agents, their targets and commission (spec 5.7).
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let Json(agents) = api::index(Authenticated(user.clone())).await?;
    let Json(targets) = targets_api::index(Authenticated(user.clone()), Query(TargetFilters::default())).await?;
    let Json(commissions) = commissions_api::index(Authenticated(user)).await?;

    Ok(inertia::render(
        "Academy/Sales/Index",
        props! { agents, targets, commissions, bank_accounts => bank_accounts().await? },
    ))
}

pub async fn store(user: Authenticated<User>, input: Valid<NewSalesAgent>) -> laravel::Result<Redirect> {
    let _ = api::store(user, input).await?;
    inertia::flash("toast", "Sales agent added.")?;

    Ok(Redirect::back())
}

pub async fn store_target(user: Authenticated<User>, input: Valid<SetTarget>) -> laravel::Result<Redirect> {
    let _ = targets_api::store(user, input).await?;
    inertia::flash("toast", "Target set.")?;

    Ok(Redirect::back())
}

pub async fn store_commission(user: Authenticated<User>, input: Valid<CalculateCommission>) -> laravel::Result<Redirect> {
    let _ = commissions_api::store(user, input).await?;
    inertia::flash("toast", "Commission calculated. Sign it off to send it for approval.")?;

    Ok(Redirect::back())
}

pub async fn store_approval(
    user: Authenticated<User>,
    commission_payout: CommissionPayout,
    input: Valid<CommissionApproval>,
) -> laravel::Result<Redirect> {
    let _ = approvals_api::store(user, commission_payout, input).await?;
    inertia::flash("toast", "Commission signed off.")?;

    Ok(Redirect::back())
}

pub async fn store_payment(
    user: Authenticated<User>,
    commission_payout: CommissionPayout,
    input: Valid<PayCommission>,
) -> laravel::Result<Redirect> {
    let _ = payments_api::store(user, commission_payout, input).await?;
    inertia::flash("toast", "Commission paid.")?;

    Ok(Redirect::back())
}
