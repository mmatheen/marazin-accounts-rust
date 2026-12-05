//! Net fee collections, the base for mentor revenue shares and sales commission (spec 5.7, 5.8):
//! money received for course fees (not awarding-body fees or credit held for later), less refunds
//! once they're settled. A refund settled after a payout simply lowers the next one.

use laravel::db;
use laravel::time::civil::Date;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Collections {
    pub collected_cents: i64,
    pub refunded_cents: i64,
}

impl Collections {
    pub fn net_cents(&self) -> i64 {
        self.collected_cents - self.refunded_cents
    }
}

pub async fn for_batch(batch_id: u64, from: Date, through: Date) -> laravel::Result<Collections> {
    let batch_id = batch_id as i64;

    let collected_cents = db::query!(
        "SELECT COALESCE(SUM(p.amount_cents - p.pass_through_cents - p.credit_cents), 0)::bigint
         FROM academy_payments p JOIN academy_enrolments e ON e.id = p.enrolment_id
         WHERE e.batch_id = {batch_id} AND p.received_on BETWEEN {from} AND {through}"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    let refunded_cents = db::query!(
        "SELECT COALESCE(SUM(r.amount_cents - r.admin_deduction_cents), 0)::bigint
         FROM academy_refunds r JOIN academy_enrolments e ON e.id = r.enrolment_id
         WHERE e.batch_id = {batch_id} AND r.approval_status = 'approved'
           AND r.settled_on BETWEEN {from} AND {through}"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    Ok(Collections {
        collected_cents,
        refunded_cents,
    })
}

pub async fn for_agent(sales_agent_id: u64, from: Date, through: Date) -> laravel::Result<Collections> {
    let agent_id = sales_agent_id as i64;

    let collected_cents = db::query!(
        "SELECT COALESCE(SUM(p.amount_cents - p.pass_through_cents - p.credit_cents), 0)::bigint
         FROM academy_payments p JOIN academy_enrolments e ON e.id = p.enrolment_id
         WHERE e.sales_agent_id = {agent_id} AND p.received_on BETWEEN {from} AND {through}"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    let refunded_cents = db::query!(
        "SELECT COALESCE(SUM(r.amount_cents - r.admin_deduction_cents), 0)::bigint
         FROM academy_refunds r JOIN academy_enrolments e ON e.id = r.enrolment_id
         WHERE e.sales_agent_id = {agent_id} AND r.approval_status = 'approved'
           AND r.settled_on BETWEEN {from} AND {through}"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    Ok(Collections {
        collected_cents,
        refunded_cents,
    })
}

/// The earliest date the Academy could have taken money, for "everything up to" totals.
pub fn beginning() -> Date {
    Date::constant(2000, 1, 1)
}
