//! The Academy's REST API (spec section 5), under `/api/academy`.

pub mod batch_transfers;
pub mod batches;
pub mod cash_deposits;
pub mod cash_handover_acknowledgements;
pub mod cash_handovers;
pub mod collection_reports;
pub mod commission_payments;
pub mod commission_payout_approvals;
pub mod commission_payouts;
pub mod courses;
pub mod discounts;
pub mod enrolment_dropouts;
pub mod enrolments;
pub mod mentor_assignments;
pub mod mentor_payout_payments;
pub mod mentor_payouts;
pub mod mentor_timesheets;
pub mod mentors;
pub mod outstanding_reports;
pub mod payhere_notifications;
pub mod payments;
pub mod refund_approvals;
pub mod refund_payments;
pub mod refunds;
pub mod sales_agents;
pub mod sales_targets;
pub mod student_imports;
pub mod students;
pub mod uncollectable_reports;

use crate::access;
use crate::actions::academy;
use crate::models::{Action, Module, User};

/// Responds `403` unless the user may take `action` in the Academy's unit.
pub async fn authorize(user: &User, action: Action) -> laravel::Result<()> {
    let unit = academy::unit().await?;

    access::authorize(user, Module::Academy, action, Some(unit.id)).await
}
