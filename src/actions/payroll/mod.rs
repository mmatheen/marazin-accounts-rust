//! Payroll operations that span several models: attendance building, leave balances, run calculation and locking,
//! and applying approval outcomes.

pub mod approvals;
pub mod attendance;
pub mod leave;
pub mod outputs;
pub mod reports;
pub mod runs;
