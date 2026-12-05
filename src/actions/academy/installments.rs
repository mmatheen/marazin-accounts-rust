use laravel::db;
use laravel::model::update;
use laravel::time::civil::Date;

use super::enrolments::Billing;
use super::ledger::{self, DEFERRED_REVENUE, Journal, PASS_THROUGH, RECEIVABLES};
use crate::models::Basis;
use crate::models::academy::{Batch, Enrolment, EnrolmentStatus, Installment, InstallmentStatus, Invoice};

/// Puts an instalment on the books once it falls due, or earlier when it's paid ahead. Instalments
/// still to come stay an off-ledger schedule (the spec's recommendation for open decision 1). The
/// first money due goes to the awarding body's pass-through fees, the rest to deferred revenue.
pub async fn post_due(
    invoice: &mut Invoice,
    batch: &Batch,
    installment: &mut Installment,
    on: Date,
) -> laravel::Result<()> {
    if installment.is_posted() {
        return Ok(());
    }

    let pass_through =
        (invoice.pass_through_cents - invoice.pass_through_billed_cents).clamp(0, installment.amount_cents);
    let revenue = installment.amount_cents - pass_through;

    ledger::post(
        Journal::for_batch(
            Basis::Accrual,
            "academy_installment_due",
            installment.id,
            on,
            batch,
            format!("{} instalment {} due", invoice.number, installment.sequence),
        )
        .debit(RECEIVABLES, installment.amount_cents)
        .credit(PASS_THROUGH, pass_through)
        .credit(DEFERRED_REVENUE, revenue),
    )
    .await?;

    let status = if installment.open_cents() > 0 {
        InstallmentStatus::Due
    } else {
        InstallmentStatus::Paid
    };

    update!(installment {
        posted_on: on,
        status,
        pass_through_cents: pass_through,
    })
    .await?;

    update!(invoice {
        pass_through_billed_cents: invoice.pass_through_billed_cents + pass_through,
        revenue_billed_cents: invoice.revenue_billed_cents + revenue,
    })
    .await?;

    Ok(())
}

/// Posts every scheduled instalment of an active enrolment that has fallen due by `on`.
pub async fn post_all_due(on: Date) -> laravel::Result<usize> {
    let due = Installment::query()
        .filter(Installment::status.eq(InstallmentStatus::Scheduled))
        .filter(Installment::due_on.le(on))
        .order_by(Installment::id.asc())
        .get()
        .await?;

    let mut posted = 0;

    for installment in due {
        let invoice = Invoice::find_or_fail(installment.invoice_id).await?;
        let enrolment = Enrolment::find_or_fail(invoice.enrolment_id).await?;

        if enrolment.status != EnrolmentStatus::Active {
            continue;
        }

        db::transaction(async |_| {
            let mut billing = Billing::load(enrolment.id).await?;
            let mut installment = Installment::find_or_fail(installment.id).await?;

            let due_on = installment.due_on;

            post_due(&mut billing.invoice, &billing.batch, &mut installment, due_on).await
        })
        .await?;

        posted += 1;
    }

    Ok(posted)
}
