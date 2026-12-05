//! Sri Lankan payroll calculation engine for Marazin (Pvt) Ltd.
//!
//! This crate is pure calculation: no database, no HTTP, no I/O. The future
//! application feeds it an employee's salary lines, attendance summary, leave
//! balances, loans and advances for one pay period, plus the statutory rate
//! book, and it returns the payslip figures per business unit.
//!
//! Where the requirement specification leaves a decision open (section 9),
//! the code is marked with `GUESS(open decision N)` or `GUESS(input N)`, and
//! the full list lives in `ASSUMPTIONS.md` next to this crate's manifest.

pub mod attendance;
pub mod calc;
pub mod component;
pub mod error;
pub mod loans;
pub mod money;
pub mod period;
pub mod rates;
pub mod variance;

pub use attendance::{
    AttendanceRules, AttendanceSummary, LateRule, LeaveBalance, LeaveTaken, LeaveUsage, NoPayDivisor, OtRule,
};
pub use calc::{
    EmployeePayInput, EmployeePayResult, MultiUnitPolicy, PayLine, PayTotals, ResultLine, UnitEmployment, UnitPay,
    calculate,
};
pub use component::{Catalogue, ComponentDef, ComponentKind, Variability};
pub use error::PayrollError;
pub use loans::{Advance, Loan, LoanRecovery};
pub use money::Rounding;
pub use period::PayPeriod;
pub use rates::{ApitBand, RateBook, StatutoryRates};
pub use variance::{Variance, compare};
