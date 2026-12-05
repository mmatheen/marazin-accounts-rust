//! Banking and cash (spec 6.3): bank accounts, petty cash boxes and cards backed by ledger
//! accounts, fund transfers, petty cash vouchers and counts, statement import, matching and reconciliation.

mod accounts;
mod petty_cash;
mod reconciliation;
mod statements;
mod transfers;

pub use accounts::{NewMoneyAccount, book_balance, open_account};
pub use petty_cash::{NewVoucher, PettyCount, count_petty_cash, record_voucher};
pub use reconciliation::{ReconciliationSummary, reconcile, summarise};
pub use statements::{ParsedLine, auto_match, categorise, import_statement, match_line, parse_rows, read_rows};
pub use transfers::{NewTransfer, complete_transfer, request_top_up, request_transfer};

use laravel::errors::Status;

#[derive(Debug, thiserror::Error, Status)]
pub enum BankingError {
    #[error("No free ledger account code is left for this kind of account.")]
    #[status(422)]
    NoFreeCode,

    #[error("A transfer needs two different active accounts.")]
    #[status(422)]
    BadTransfer,

    #[error("Transfers between different currencies are not supported yet.")]
    #[status(422)]
    CurrencyMismatch,

    #[error("This needs a petty cash box.")]
    #[status(422)]
    NotPettyCash,

    #[error("The petty cash box holds only {0} cents.")]
    #[status(422)]
    NotEnoughCash(i64),

    #[error("The box is already at or above its float.")]
    #[status(422)]
    NoTopUpNeeded,

    #[error("The file has no header row with a date, a description and an amount (or debit and credit) column.")]
    #[status(422)]
    NoHeader,

    #[error("Row {row}: {problem}")]
    #[status(422)]
    BadRow { row: usize, problem: String },

    #[error("Statements can be imported as CSV, XLSX or XLS.")]
    #[status(422)]
    UnsupportedFile,

    #[error("That journal line does not match this statement line.")]
    #[status(422)]
    LineMismatch,

    #[error("This statement line is already matched.")]
    #[status(422)]
    AlreadyMatched,

    #[error("{0} statement lines up to that date are still unmatched.")]
    #[status(422)]
    UnmatchedLines(i64),

    #[error("The books ({book} cents after uncleared items) do not agree with the statement ({statement} cents).")]
    #[status(422)]
    OutOfBalance { book: i64, statement: i64 },
}
