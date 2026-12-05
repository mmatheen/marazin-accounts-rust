use laravel::db;
use laravel::model::{create, update};
use laravel::time::civil::Date;

use super::invoices::project_cost_centre;
use super::{BillingError, rupees_of};
use crate::actions::ledger::{self, Line, Posting};
use crate::actions::numbering;
use crate::approvals::{self, NewApproval};
use crate::models::{
    Basis, ClientPayment, ClientPaymentAllocation, ClientRefund, CreditNote, Invoice, RefundStatus, TransactionType,
    User,
};

#[derive(Clone, Debug)]
pub struct Allocation {
    pub invoice_id: u64,
    pub amount_cents: i64,
}

#[derive(Clone, Debug)]
pub struct PaymentInput {
    pub business_unit_id: u64,
    pub location_id: u64,
    pub client_id: u64,
    pub account_id: u64,
    pub received_on: Date,
    pub amount_cents: i64,
    pub method: String,
    pub reference: Option<String>,
    pub allocations: Vec<Allocation>,
    pub created_by_id: Option<u64>,
}

/// Records money received from a client, settling the invoices it is allocated to. Anything left
/// unallocated is held as a customer advance. Posts an accrual entry against receivables and a
/// cash entry that recognises the settled invoices' revenue.
pub async fn receive(input: PaymentInput) -> laravel::Result<ClientPayment> {
    let allocated: i64 = input.allocations.iter().map(|allocation| allocation.amount_cents).sum();
    if input.amount_cents <= 0 || allocated > input.amount_cents {
        return Err(BillingError::TooMuch(allocated).into());
    }
    let unallocated = input.amount_cents - allocated;

    db::transaction(async |_| {
        let number = numbering::next(input.business_unit_id, "RCT").await?;
        let payment = create!(ClientPayment {
            business_unit_id: input.business_unit_id,
            location_id: input.location_id,
            client_id: input.client_id,
            account_id: input.account_id,
            number: &number,
            received_on: input.received_on,
            amount_cents: input.amount_cents,
            method: &input.method,
            reference: input.reference.clone(),
            created_by_id: input.created_by_id,
        })
        .await?;

        let receivables = ledger::account_for("billing.receivables", input.business_unit_id).await?;
        let memo = format!("Receipt {number}");
        let base = || {
            Posting::new(
                input.business_unit_id,
                input.location_id,
                input.received_on,
                "client_payment",
                &memo,
            )
            .source_id(payment.id)
            .line(Line::debit(input.account_id, input.amount_cents))
        };
        let mut accrual = base().basis(Basis::Accrual);
        let mut cash = base().basis(Basis::Cash);

        for allocation in &input.allocations {
            let mut invoice = open_invoice(allocation.invoice_id, input.client_id, input.business_unit_id).await?;
            if allocation.amount_cents > invoice.outstanding_cents() {
                return Err(BillingError::TooMuch(allocation.amount_cents).into());
            }

            create!(ClientPaymentAllocation {
                client_payment_id: payment.id,
                invoice_id: invoice.id,
                amount_cents: allocation.amount_cents,
            })
            .await?;

            let cost_centre = project_cost_centre(invoice.project_id).await?;
            accrual = accrual.line(
                Line::credit(receivables, allocation.amount_cents)
                    .cost_centre(cost_centre)
                    .description(invoice.number.clone().unwrap_or_default()),
            );
            cash = cash.lines(
                ledger::proportional_lines(invoice_entry(&invoice)?, receivables, allocation.amount_cents).await?,
            );

            let paid_cents = invoice.paid_cents + allocation.amount_cents;
            let status = Invoice {
                paid_cents,
                ..invoice.clone()
            }
            .settled_status();
            update!(invoice { paid_cents, status }).await?;
        }

        if unallocated > 0 {
            accrual = accrual.line(Line::credit("billing.customer_advances", unallocated));
            cash = cash.line(Line::credit("billing.customer_advances", unallocated));
        }

        ledger::post(accrual).await?;
        ledger::post(cash).await?;

        Ok(payment)
    })
    .await
}

/// Issues a credit note that reduces what the client owes on an invoice and reverses the
/// matching share of its revenue (accrual basis only: no cash moves until a refund).
pub async fn credit(
    mut invoice: Invoice,
    amount_cents: i64,
    issued_on: Date,
    reason: &str,
    created_by_id: Option<u64>,
) -> laravel::Result<CreditNote> {
    if !invoice.is_open() && invoice.status != crate::models::InvoiceStatus::Paid {
        return Err(BillingError::InvoiceNotOpen(invoice.id).into());
    }
    if amount_cents <= 0 || amount_cents > invoice.total_cents - invoice.credited_cents {
        return Err(BillingError::TooMuch(amount_cents).into());
    }

    db::transaction(async |_| {
        let number = numbering::next(invoice.business_unit_id, "CN").await?;
        let note = create!(CreditNote {
            invoice_id: invoice.id,
            number: &number,
            issued_on,
            amount_cents,
            reason,
            created_by_id,
        })
        .await?;

        let receivables = ledger::account_for("billing.receivables", invoice.business_unit_id).await?;
        let cost_centre = project_cost_centre(invoice.project_id).await?;
        let reversed = ledger::proportional_lines(invoice_entry(&invoice)?, receivables, amount_cents)
            .await?
            .iter()
            .map(Line::reversed)
            .collect::<Vec<_>>();

        ledger::post(
            Posting::new(
                invoice.business_unit_id,
                invoice.location_id,
                issued_on,
                "credit_note",
                format!("Credit note {number}"),
            )
            .source_id(note.id)
            .basis(Basis::Accrual)
            .lines(reversed)
            .line(Line::credit(receivables, amount_cents).cost_centre(cost_centre)),
        )
        .await?;

        let credited_cents = invoice.credited_cents + amount_cents;
        let status = Invoice {
            credited_cents,
            ..invoice.clone()
        }
        .settled_status();
        update!(invoice { credited_cents, status }).await?;

        Ok(note)
    })
    .await
}

/// Opens a refund of a client's credit on an invoice and sends it for approval. It is paid out
/// by `pay_refund` once approved.
pub async fn request_refund(
    requester: &User,
    invoice: &Invoice,
    account_id: u64,
    amount_cents: i64,
    paid_on: Date,
    reason: &str,
) -> laravel::Result<ClientRefund> {
    if amount_cents <= 0 || amount_cents > -invoice.outstanding_cents() {
        return Err(BillingError::TooMuch(amount_cents).into());
    }

    db::transaction(async |_| {
        let refund = create!(ClientRefund {
            invoice_id: invoice.id,
            account_id,
            paid_on,
            amount_cents,
            reason,
            status: RefundStatus::Requested,
            created_by_id: requester.id,
        })
        .await?;

        approvals::submit(
            requester,
            NewApproval {
                transaction_type: TransactionType::Refund,
                business_unit_id: invoice.business_unit_id,
                amount: rupees_of(amount_cents),
                subject_type: "client_refund".into(),
                subject_id: Some(refund.id),
                summary: format!("Refund on {}: {reason}", invoice.number.as_deref().unwrap_or_default()),
                payload: serde_json::json!({ "invoice_id": invoice.id, "amount_cents": amount_cents }),
            },
        )
        .await?;

        Ok(refund)
    })
    .await
}

/// Pays an approved refund from its bank or cash account.
pub async fn pay_refund(mut refund: ClientRefund) -> laravel::Result<ClientRefund> {
    if refund.status != RefundStatus::Requested {
        return Ok(refund);
    }

    db::transaction(async |_| {
        let mut invoice = Invoice::find_or_fail(refund.invoice_id).await?;
        if refund.amount_cents > -invoice.outstanding_cents() {
            return Err(BillingError::TooMuch(refund.amount_cents).into());
        }

        let receivables = ledger::account_for("billing.receivables", invoice.business_unit_id).await?;
        let cost_centre = project_cost_centre(invoice.project_id).await?;
        let memo = format!("Refund on {}", invoice.number.as_deref().unwrap_or_default());
        let base = || {
            Posting::new(
                invoice.business_unit_id,
                invoice.location_id,
                refund.paid_on,
                "client_refund",
                &memo,
            )
            .source_id(refund.id)
            .line(Line::credit(refund.account_id, refund.amount_cents))
        };

        ledger::post(
            base()
                .basis(Basis::Accrual)
                .line(Line::debit(receivables, refund.amount_cents).cost_centre(cost_centre)),
        )
        .await?;

        let revenue = ledger::proportional_lines(invoice_entry(&invoice)?, receivables, refund.amount_cents).await?;
        ledger::post(base().basis(Basis::Cash).lines(revenue.iter().map(Line::reversed))).await?;

        let refunded_cents = invoice.refunded_cents + refund.amount_cents;
        let status = Invoice {
            refunded_cents,
            ..invoice.clone()
        }
        .settled_status();
        update!(invoice { refunded_cents, status }).await?;

        update!(refund {
            status: RefundStatus::Paid
        })
        .await?;

        Ok(refund)
    })
    .await
}

async fn open_invoice(invoice_id: u64, client_id: u64, business_unit_id: u64) -> laravel::Result<Invoice> {
    let invoice = Invoice::find_or_fail(invoice_id).await?;

    if invoice.client_id != client_id || invoice.business_unit_id != business_unit_id {
        return Err(BillingError::ForeignInvoice(invoice_id).into());
    }
    if !invoice.is_open() {
        return Err(BillingError::InvoiceNotOpen(invoice_id).into());
    }

    Ok(invoice)
}

fn invoice_entry(invoice: &Invoice) -> laravel::Result<u64> {
    invoice
        .journal_entry_id
        .ok_or_else(|| BillingError::InvoiceNotOpen(invoice.id).into())
}
