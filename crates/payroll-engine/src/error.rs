use std::fmt;

use crate::period::PayPeriod;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PayrollError {
    /// A pay line names a component code that is not in the catalogue.
    UnknownComponent(String),
    /// A pay line uses a component of the wrong kind (e.g. a deduction where an earning is expected).
    WrongComponentKind { code: String, expected: &'static str },
    /// The rate book has no statutory rates effective on or before this period.
    NoRatesForPeriod(PayPeriod),
    /// Input that cannot be calculated, such as a negative amount.
    InvalidInput(String),
}

impl fmt::Display for PayrollError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownComponent(c) => write!(f, "unknown salary component `{c}`"),
            Self::WrongComponentKind { code, expected } => {
                write!(f, "component `{code}` is not an {expected}")
            }
            Self::NoRatesForPeriod(p) => write!(f, "no statutory rates effective for {p}"),
            Self::InvalidInput(m) => write!(f, "invalid input: {m}"),
        }
    }
}

impl std::error::Error for PayrollError {}
