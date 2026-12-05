//! Software & Marketing billing (spec 6.1): quotations, invoices, recurring invoices, payments
//! received, credit notes and refunds. Each step that moves money posts through the ledger.

mod invoices;
mod payments;
mod quotations;
mod recurring;
mod statements;

pub use invoices::{InvoiceDraft, LineInput, create_invoice, issue, remind_overdue, replace_lines, void};
pub use payments::{Allocation, PaymentInput, credit, pay_refund, receive, request_refund};
pub use quotations::{QuotationDraft, convert, create_quotation, submit};
pub use recurring::generate_due;
pub use statements::{Statement, StatementRow, statement};

use laravel::errors::Status;
use laravel::numeric::Decimal;

#[derive(Debug, thiserror::Error, Status)]
pub enum BillingError {
    #[error("Only draft invoices can be changed or issued.")]
    #[status(422)]
    NotDraft,

    #[error("An invoice needs at least one line and a total above zero.")]
    #[status(422)]
    EmptyInvoice,

    #[error("Invoice {0} is not open for payment.")]
    #[status(422)]
    InvoiceNotOpen(u64),

    #[error("Invoice {0} belongs to another client or unit.")]
    #[status(422)]
    ForeignInvoice(u64),

    #[error("{0} is more than the amount available.")]
    #[status(422)]
    TooMuch(i64),

    #[error("Invoices with payments or credit notes can't be voided; issue a credit note instead.")]
    #[status(422)]
    HasSettlements,

    #[error("Only approved quotations can be converted.")]
    #[status(422)]
    QuotationNotApproved,

    #[error("Only draft or rejected quotations can be sent for approval.")]
    #[status(422)]
    QuotationNotDraft,
}

/// LKR cents for `quantity` × `unit_price_cents`, rounded to the cent.
pub fn line_amount(quantity: &Decimal, unit_price_cents: i64) -> i64 {
    (quantity * &Decimal::from(unit_price_cents))
        .round(0)
        .to_i64()
        .unwrap_or(i64::MAX)
}

pub(crate) fn rupees(cents: i64) -> Decimal {
    Decimal::from(cents) / Decimal::from(100)
}
