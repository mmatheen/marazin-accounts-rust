use laravel::db;
use laravel::model::{create, update};
use laravel::time::civil::Date;

use super::enrolments::Billing;
use super::ledger::{self, COURSE_REVENUE, DEFERRED_REVENUE, Journal};
use super::{months_through, share};
use crate::models::Basis;
use crate::models::academy::{Batch, Invoice, RevenueRecognition};

/// Recognises an invoice's fee revenue straight-line over the batch's months (spec 5.2), never
/// ahead of what has been billed. Re-running for the same date changes nothing; a later run after
/// a discount or refund catches up or reverses the difference.
pub async fn recognise(invoice: &mut Invoice, batch: &Batch, through: Date) -> laravel::Result<i64> {
    let elapsed = months_through(batch.starts_on, through).min(batch.revenue_months);
    let straight_line = share(
        invoice.revenue_cents,
        i64::from(elapsed),
        i64::from(batch.revenue_months),
    );
    let target = straight_line.min(invoice.revenue_billed_cents).max(0);
    let delta = target - invoice.revenue_recognised_cents;

    if delta == 0 {
        return Ok(0);
    }

    let recognition = create!(RevenueRecognition {
        invoice_id: invoice.id,
        month: through.first_of_month(),
        amount_cents: delta,
    })
    .await?;

    ledger::post(
        Journal::for_batch(
            Basis::Accrual,
            "academy_revenue_recognition",
            recognition.id,
            through,
            batch,
            format!("{} revenue through {through}", invoice.number),
        )
        .debit(DEFERRED_REVENUE, delta)
        .credit(COURSE_REVENUE, delta),
    )
    .await?;

    update!(invoice {
        revenue_recognised_cents: target
    })
    .await?;

    Ok(delta)
}

/// Runs recognition for every invoice; scheduled daily so each month's share lands in its month.
pub async fn recognise_all(through: Date) -> laravel::Result<i64> {
    let invoice_ids = Invoice::query().order_by(Invoice::id.asc()).pluck(Invoice::id).await?;
    let mut total = 0;

    for id in invoice_ids {
        total += db::transaction(async |_| {
            let invoice = Invoice::find_or_fail(id).await?;
            let mut billing = Billing::load(invoice.enrolment_id).await?;

            recognise(&mut billing.invoice, &billing.batch, through).await
        })
        .await?;
    }

    Ok(total)
}
