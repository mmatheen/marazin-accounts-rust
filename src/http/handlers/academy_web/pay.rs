use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use super::{bank_accounts, batch_choices};
use crate::http::handlers::academy::commission_payments::{self as commission_payments_api, PayCommission};
use crate::http::handlers::academy::commission_payout_approvals::{
    self as commission_approvals_api, CommissionApproval,
};
use crate::http::handlers::academy::commission_payouts::{self as commissions_api, CalculateCommission};
use crate::http::handlers::academy::mentor_assignments::{self as assignments_api, AssignmentFilters};
use crate::http::handlers::academy::mentor_payout_payments::{self as payout_payments_api, PayPayout};
use crate::http::handlers::academy::mentor_payouts::{self as payouts_api, CalculatePayout, PayoutFilters};
use crate::http::handlers::academy::mentor_timesheets::{self as timesheets_api, SubmitTimesheet};
use crate::http::handlers::academy::sales_agents as agents_api;
use crate::http::handlers::academy::sales_targets::{self as targets_api, TargetFilters};
use crate::models::User;
use crate::models::academy::{CommissionPayout, Mentor, MentorAssignment, MentorPayout, MentorTimesheet};

/// A mentor's assignment on a batch, named for select boxes and tables.
#[derive(Serialize)]
pub struct AssignmentLabel {
    id: u64,
    batch_id: u64,
    mentor: String,
    model: crate::models::academy::PaymentModel,
}

/// Mentor and agent pay: mentor payouts, timesheets for hourly mentors, and sales commission.
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let Json(payouts) = payouts_api::index(Authenticated(user.clone()), Query(PayoutFilters::default())).await?;
    let Json(assignments) =
        assignments_api::index(Authenticated(user.clone()), Query(AssignmentFilters::default())).await?;
    let Json(commissions) = commissions_api::index(Authenticated(user.clone())).await?;
    let Json(targets) = targets_api::index(Authenticated(user.clone()), Query(TargetFilters::default())).await?;
    let Json(agents) = agents_api::index(Authenticated(user)).await?;
    let timesheets = MentorTimesheet::query()
        .order_by(MentorTimesheet::worked_on.desc())
        .limit(200)
        .get()
        .await?;

    let mentors = Mentor::query().get().await?;
    let assignments: Vec<AssignmentLabel> = assignments
        .iter()
        .map(|assignment| AssignmentLabel {
            id: assignment.id,
            batch_id: assignment.batch_id,
            mentor: mentors
                .iter()
                .find(|mentor| mentor.id == assignment.mentor_id)
                .map(|mentor| mentor.name.clone())
                .unwrap_or_default(),
            model: assignment.model,
        })
        .collect();

    Ok(inertia::render(
        "Academy/Pay/Index",
        props! {
            payouts,
            timesheets,
            assignments,
            commissions,
            targets,
            agents,
            batches => batch_choices().await?,
            bank_accounts => bank_accounts().await?,
        },
    ))
}

pub async fn store_payout(user: Authenticated<User>, input: Valid<CalculatePayout>) -> laravel::Result<Redirect> {
    let (_, Json(payout)) = payouts_api::store(user, input).await?;
    let message = if payout.amount_cents > 0 {
        "Payout calculated and sent for approval."
    } else {
        "Nothing more is owed on this assignment yet."
    };
    inertia::flash("toast", message)?;

    Ok(Redirect::back())
}

pub async fn store_payout_payment(
    user: Authenticated<User>,
    mentor_payout: MentorPayout,
    input: Valid<PayPayout>,
) -> laravel::Result<Redirect> {
    let _ = payout_payments_api::store(user, mentor_payout, input).await?;
    inertia::flash("toast", "Payout paid.")?;

    Ok(Redirect::back())
}

pub async fn store_timesheet(
    user: Authenticated<User>,
    mentor_assignment: MentorAssignment,
    input: Valid<SubmitTimesheet>,
) -> laravel::Result<Redirect> {
    let _ = timesheets_api::store(user, mentor_assignment, input).await?;
    inertia::flash("toast", "Timesheet submitted for approval.")?;

    Ok(Redirect::back())
}

pub async fn store_commission(
    user: Authenticated<User>,
    input: Valid<CalculateCommission>,
) -> laravel::Result<Redirect> {
    let _ = commissions_api::store(user, input).await?;
    inertia::flash("toast", "Commission calculated and sent for approval.")?;

    Ok(Redirect::back())
}

pub async fn store_commission_approval(
    user: Authenticated<User>,
    commission_payout: CommissionPayout,
    input: Valid<CommissionApproval>,
) -> laravel::Result<Redirect> {
    let _ = commission_approvals_api::store(user, commission_payout, input).await?;
    inertia::flash("toast", "Commission approved.")?;

    Ok(Redirect::back())
}

pub async fn store_commission_payment(
    user: Authenticated<User>,
    commission_payout: CommissionPayout,
    input: Valid<PayCommission>,
) -> laravel::Result<Redirect> {
    let _ = commission_payments_api::store(user, commission_payout, input).await?;
    inertia::flash("toast", "Commission paid.")?;

    Ok(Redirect::back())
}
