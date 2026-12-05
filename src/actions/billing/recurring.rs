use laravel::model::update;
use laravel::time::ToSpan;
use laravel::time::civil::Date;

use super::invoices::{InvoiceDraft, LineInput, create_invoice, issue};
use crate::models::{Invoice, InvoiceType, RecurringInvoice};

/// Raises every recurring invoice due on or before `today`, catching up missed runs. Schedules
/// set to auto-issue are issued (and so announced for sending); the rest stay as drafts.
pub async fn generate_due(today: Date) -> laravel::Result<Vec<Invoice>> {
    let schedules = RecurringInvoice::query()
        .filter(RecurringInvoice::is_active.eq(true))
        .filter(RecurringInvoice::next_run_on.le(today))
        .get()
        .await?;

    let mut invoices = Vec::new();

    for mut schedule in schedules {
        while schedule.is_active && schedule.next_run_on <= today {
            let run_on = schedule.next_run_on;

            if schedule.ends_on.is_some_and(|ends_on| run_on > ends_on) {
                update!(schedule { is_active: false }).await?;
                break;
            }

            let invoice = create_invoice(InvoiceDraft {
                business_unit_id: schedule.business_unit_id,
                location_id: schedule.location_id,
                client_id: schedule.client_id,
                project_id: schedule.project_id,
                invoice_type: InvoiceType::Recurring,
                issued_on: run_on,
                due_on: None,
                discount_cents: 0,
                notes: Some(schedule.name.clone()),
                lines: schedule
                    .lines
                    .0
                    .iter()
                    .map(|line| LineInput {
                        description: line.description.clone(),
                        quantity: line.quantity.clone(),
                        unit_price_cents: line.unit_price_cents,
                        account_id: line.account_id,
                    })
                    .collect(),
                quotation_id: None,
                recurring_invoice_id: Some(schedule.id),
                created_by_id: None,
            })
            .await?;

            let invoice = if schedule.auto_issue {
                issue(invoice).await?
            } else {
                invoice
            };
            invoices.push(invoice);

            let next_run_on = run_on.checked_add(schedule.frequency.months().months())?;
            update!(schedule { next_run_on }).await?;
        }
    }

    Ok(invoices)
}
