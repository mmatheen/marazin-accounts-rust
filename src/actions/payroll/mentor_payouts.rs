//! Academy staff-mentor payouts paid through payroll (spec 5.4 and 4.2).
//!
//! The Academy approves a payout on the `payroll` channel and leaves it unpaid. The run for the mentor payout unit
//! claims every approved, unpaid payout up to the end of its month for the employees it pays, adds them as a MENTOR
//! earning, and marks them paid on the run's pay date when it locks. A deleted run releases its claims.

use laravel::db;
use laravel::time::civil::Date;

use crate::config::payroll::Payroll;
use crate::models::BusinessUnit;
use crate::models::payroll::{PayrollRun, RunKind};

pub const COMPONENT: &str = "MENTOR";

/// GUESS: the Academy's payouts are paid by the Academy's unit (`PAYROLL_MENTOR_PAYOUT_UNIT`, default MA), in its
/// regular run or a leaver's final settlement.
pub async fn pays_mentors(run: &PayrollRun) -> laravel::Result<bool> {
    if !matches!(run.kind, RunKind::Regular | RunKind::FinalSettlement) {
        return Ok(false);
    }
    let unit = BusinessUnit::find_or_fail(run.business_unit_id).await?;
    Ok(unit.code == Payroll::current().mentor_payout_unit)
}

/// Releases this run's earlier claims, then claims the payouts it should pay now.
pub async fn claim(run: &PayrollRun, employee_ids: &[u64]) -> laravel::Result<()> {
    let run_id = run.id;
    db::query!("UPDATE academy_mentor_payouts SET payroll_run_id = NULL WHERE payroll_run_id = {run_id}")
        .update()
        .await?;
    if employee_ids.is_empty() || !pays_mentors(run).await? {
        return Ok(());
    }

    let period_end: Date = run.period.last_of_month();
    let ids: Vec<i64> = employee_ids.iter().map(|id| *id as i64).collect();
    db::query!(
        "UPDATE academy_mentor_payouts AS p SET payroll_run_id = {run_id}, updated_at = now()
         FROM academy_mentor_assignments AS a, academy_mentors AS m
         WHERE a.id = p.mentor_assignment_id AND m.id = a.mentor_id
           AND p.channel = 'payroll' AND p.approval_status = 'approved'
           AND p.paid_on IS NULL AND p.payroll_run_id IS NULL
           AND p.through_on <= {period_end}
           AND m.employee_id IN ({...ids})"
    )
    .update()
    .await?;
    Ok(())
}

/// What the given runs owe this employee in mentor payouts.
pub async fn amount(run_ids: &[u64], employee_id: u64) -> laravel::Result<rust_decimal::Decimal> {
    if run_ids.is_empty() {
        return Ok(rust_decimal::Decimal::ZERO);
    }
    let runs: Vec<i64> = run_ids.iter().map(|id| *id as i64).collect();
    let employee = employee_id as i64;
    let cents = db::query!(
        "SELECT COALESCE(SUM(p.amount_cents), 0)::bigint
         FROM academy_mentor_payouts AS p
         JOIN academy_mentor_assignments AS a ON a.id = p.mentor_assignment_id
         JOIN academy_mentors AS m ON m.id = a.mentor_id
         WHERE p.payroll_run_id IN ({...runs}) AND m.employee_id = {employee}"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);
    Ok(rust_decimal::Decimal::new(cents, 2))
}

/// Called when the run locks.
pub async fn mark_paid(run: &PayrollRun) -> laravel::Result<()> {
    let (run_id, pay_date) = (run.id, run.pay_date);
    db::query!(
        "UPDATE academy_mentor_payouts SET paid_on = {pay_date}, updated_at = now() WHERE payroll_run_id = {run_id}"
    )
    .update()
    .await?;
    Ok(())
}
