//! Purchases and expenses (spec 6.2): vendor bills, expenses paid at once, vendor credits and
//! payments made, in LKR or a foreign currency, split across units or cost centres.

mod bills;
mod payments;

pub use bills::{BillDraft, BillLineInput, LineSplit, create_bill, post_bill, split_by_percent, split_line, submit};
pub use payments::{BillAllocation, VendorPaymentInput, credit_bill, pay};

use laravel::errors::Status;

#[derive(Debug, thiserror::Error, Status)]
pub enum PurchaseError {
    #[error("Only draft or rejected bills can be sent for approval.")]
    #[status(422)]
    NotDraft,

    #[error("A bill needs at least one line.")]
    #[status(422)]
    NoLines,

    #[error("Every expense needs its receipt or bill attached first.")]
    #[status(422)]
    MissingAttachment,

    #[error("An expense needs the account it was paid from.")]
    #[status(422)]
    MissingPaidFrom,

    #[error("Bill {0} is not open for payment.")]
    #[status(422)]
    BillNotOpen(u64),

    #[error("Bill {0} belongs to another vendor or unit.")]
    #[status(422)]
    ForeignBill(u64),

    #[error("{0} is more than the amount available.")]
    #[status(422)]
    TooMuch(i64),

    #[error("The payment must equal the bills it settles unless a bill is in a foreign currency.")]
    #[status(422)]
    PaymentMismatch,

    #[error("Splits must all be percentages adding up to 100, or LKR amounts adding up to the line.")]
    #[status(422)]
    BadSplit,
}
