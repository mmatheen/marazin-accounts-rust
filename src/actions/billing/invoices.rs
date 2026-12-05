use laravel::db;
use laravel::model::{create, row, update};
use laravel::numeric::Decimal;
use laravel::time::ToSpan;
use laravel::time::civil::Date;

use super::{BillingError, line_amount};
use crate::actions::ledger::{self, Line, Posting};
use crate::actions::numbering;
use crate::events::{InvoiceIssued, InvoiceOverdue};
use crate::models::{Basis, Client, Invoice, InvoiceLine, InvoiceStatus, InvoiceType, Project, TaxSetting};

#[derive(Clone, Debug)]
pub struct LineInput {
    pub description: String,
    pub quantity: Decimal,
    pub unit_price_cents: i64,
    pub account_id: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct InvoiceDraft {
    pub business_unit_id: u64,
    pub location_id: u64,
    pub client_id: u64,
    pub project_id: Option<u64>,
    pub invoice_type: InvoiceType,
    pub issued_on: Date,
    pub due_on: Option<Date>,
    pub discount_cents: i64,
    pub notes: Option<String>,
    pub lines: Vec<LineInput>,
    pub quotation_id: Option<u64>,
    pub recurring_invoice_id: Option<u64>,
    pub created_by_id: Option<u64>,
}

/// Saves a draft invoice. Nothing reaches the ledger until it is issued.
pub async fn create_invoice(draft: InvoiceDraft) -> laravel::Result<Invoice> {
    let client = Client::find_or_fail(draft.client_id).await?;
    let due_on = match draft.due_on {
        Some(due_on) => due_on,
        None => draft.issued_on.checked_add(i64::from(client.credit_days).days())?,
    };

    db::transaction(async |_| {
        let mut invoice = create!(Invoice {
            business_unit_id: draft.business_unit_id,
            location_id: draft.location_id,
            client_id: draft.client_id,
            project_id: draft.project_id,
            quotation_id: draft.quotation_id,
            recurring_invoice_id: draft.recurring_invoice_id,
            invoice_type: draft.invoice_type,
            status: InvoiceStatus::Draft,
            issued_on: draft.issued_on,
            due_on,
            notes: draft.notes.clone(),
            created_by_id: draft.created_by_id,
        })
        .await?;

        Box::pin(replace_lines(&mut invoice, &draft.lines, draft.discount_cents)).await?;

        Ok(invoice)
    })
    .await
}

/// Replaces a draft invoice's lines and discount, recomputing its total.
pub async fn replace_lines(invoice: &mut Invoice, lines: &[LineInput], discount_cents: i64) -> laravel::Result<()> {
    if invoice.status != InvoiceStatus::Draft {
        return Err(BillingError::NotDraft.into());
    }

    let subtotal: i64 = lines
        .iter()
        .map(|line| line_amount(&line.quantity, line.unit_price_cents))
        .sum();

    db::transaction(async |_| {
        InvoiceLine::query()
            .filter(InvoiceLine::invoice_id.eq(invoice.id))
            .delete()
            .await?;

        if !lines.is_empty() {
            InvoiceLine::insert(lines.iter().map(|line| {
                row!(InvoiceLine {
                    invoice_id: invoice.id,
                    account_id: line.account_id,
                    description: &line.description,
                    quantity: &line.quantity,
                    unit_price_cents: line.unit_price_cents,
                    amount_cents: line_amount(&line.quantity, line.unit_price_cents),
                })
            }))
            .await?;
        }

        let net = subtotal - discount_cents;
        let tax_cents = match TaxSetting::first_where(TaxSetting::business_unit_id.eq(invoice.business_unit_id)).await?
        {
            Some(setting) => setting.tax_on(net),
            None => 0,
        };
        update!(invoice {
            discount_cents,
            tax_cents,
            total_cents: net + tax_cents,
        })
        .await
    })
    .await
}

/// Numbers the invoice, posts it to receivables (accrual basis), and announces it for delivery.
pub async fn issue(mut invoice: Invoice) -> laravel::Result<Invoice> {
    if invoice.status != InvoiceStatus::Draft {
        return Err(BillingError::NotDraft.into());
    }

    let lines = invoice.lines().get().await?;
    if lines.is_empty() || invoice.total_cents <= 0 {
        return Err(BillingError::EmptyInvoice.into());
    }

    db::transaction(async |_| {
        let number = numbering::next(invoice.business_unit_id, "INV").await?;
        let cost_centre = project_cost_centre(invoice.project_id).await?;

        let mut posting = Posting::new(
            invoice.business_unit_id,
            invoice.location_id,
            invoice.issued_on,
            "invoice",
            format!("Invoice {number}"),
        )
        .source_id(invoice.id)
        .basis(Basis::Accrual)
        .line(Line::debit("billing.receivables", invoice.total_cents).cost_centre(cost_centre));
        posting.created_by_id = invoice.created_by_id;

        if invoice.discount_cents > 0 {
            posting = posting.line(Line::debit("billing.discounts", invoice.discount_cents).cost_centre(cost_centre));
        }

        for line in lines.iter().filter(|line| line.amount_cents > 0) {
            let credit = match line.account_id {
                Some(account_id) => Line::credit(account_id, line.amount_cents),
                None => Line::credit(invoice.invoice_type.revenue_key(), line.amount_cents),
            };
            posting = posting.line(credit.cost_centre(cost_centre).description(&line.description));
        }

        if invoice.tax_cents > 0 {
            posting = posting.line(Line::credit("tax.output", invoice.tax_cents));
        }

        let entry = ledger::post(posting).await?;

        update!(invoice {
            number,
            status: InvoiceStatus::Issued,
            journal_entry_id: entry.id,
        })
        .await?;

        InvoiceIssued { invoice_id: invoice.id }.dispatch().await?;

        Ok(invoice)
    })
    .await
}

/// Voids an issued invoice nobody has paid or credited, reversing its ledger entry.
pub async fn void(mut invoice: Invoice, date: Date) -> laravel::Result<Invoice> {
    if invoice.status == InvoiceStatus::Draft {
        update!(invoice {
            status: InvoiceStatus::Void
        })
        .await?;
        return Ok(invoice);
    }

    if invoice.paid_cents > 0 || invoice.credited_cents > 0 || !invoice.is_open() {
        return Err(BillingError::HasSettlements.into());
    }

    db::transaction(async |_| {
        if let Some(entry_id) = invoice.journal_entry_id {
            let entry = crate::models::JournalEntry::find_or_fail(entry_id).await?;
            let memo = format!("Void {}", invoice.number.as_deref().unwrap_or_default());
            ledger::reverse(&entry, date, &memo).await?;
        }

        update!(invoice {
            status: InvoiceStatus::Void
        })
        .await?;

        Ok(invoice)
    })
    .await
}

/// Announces each open invoice that is past due and hasn't been reminded in the last week.
pub async fn remind_overdue(today: Date) -> laravel::Result<Vec<u64>> {
    let week_ago = laravel::now().timestamp() - 168.hours();

    let invoices = Invoice::query()
        .filter(Invoice::status.is_in([InvoiceStatus::Issued, InvoiceStatus::PartiallyPaid]))
        .filter(Invoice::due_on.lt(today))
        .filter(Invoice::reminded_at.is_null() | Invoice::reminded_at.lt(week_ago))
        .get()
        .await?;

    let mut reminded = Vec::new();

    for mut invoice in invoices {
        if invoice.outstanding_cents() <= 0 {
            continue;
        }

        update!(invoice {
            reminded_at: laravel::now()
        })
        .await?;
        InvoiceOverdue { invoice_id: invoice.id }.dispatch().await?;
        reminded.push(invoice.id);
    }

    Ok(reminded)
}

pub(super) async fn project_cost_centre(project_id: Option<u64>) -> laravel::Result<Option<u64>> {
    let Some(project_id) = project_id else {
        return Ok(None);
    };

    Ok(Project::find(project_id)
        .await?
        .and_then(|project| project.cost_centre_id))
}
