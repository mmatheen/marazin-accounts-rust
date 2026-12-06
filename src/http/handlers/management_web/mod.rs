//! Screens for investors, budgets, reports and monthly figures (spec section 7). Like the payroll screens, each
//! handler calls the matching JSON handler so permissions, validation and audit stay in one place.

pub mod approvals;
pub mod budgets;
pub mod investors;
pub mod monthly_figures;
pub mod reports;
