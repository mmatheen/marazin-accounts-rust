use laravel::prelude::*;

use crate::http::handlers::academy::{
    batch_transfers, batches, cash_deposits, cash_handover_acknowledgements, cash_handovers, collection_reports,
    commission_payments, commission_payout_approvals, commission_payouts, courses, discounts, enrolment_dropouts,
    enrolments, mentor_assignments, mentor_payout_payments, mentor_payouts, mentor_timesheets, mentors,
    outstanding_reports, payments, refund_approvals, refund_payments, refunds, sales_agents, sales_targets,
    student_imports, students, uncollectable_reports,
};

/// The Academy's API, mounted at `/api/academy` behind bearer-token authentication.
pub fn routes(route: &mut Router) {
    route.get("/courses", courses::index);
    route.post("/courses", courses::store);
    route.get("/courses/{course}", courses::show);
    route.patch("/courses/{course}", courses::update);
    route.get("/batches", batches::index);
    route.post("/batches", batches::store);
    route.get("/batches/{batch}", batches::show);

    route.get("/students", students::index);
    route.post("/students", students::store);
    route.get("/students/{student}", students::show);
    route.patch("/students/{student}", students::update);
    route.post("/student-imports", student_imports::store);

    route.get("/enrolments", enrolments::index);
    route.post("/enrolments", enrolments::store);
    route.get("/enrolments/{enrolment}", enrolments::show);
    route.post("/enrolments/{enrolment}/dropout", enrolment_dropouts::store);
    route.post("/enrolments/{enrolment}/transfer", batch_transfers::store);

    route.get("/payments", payments::index);
    route.post("/payments", payments::store);
    route.get("/payments/{payment}", payments::show);
    route.get("/cash-handovers", cash_handovers::index);
    route.post("/cash-handovers", cash_handovers::store);
    route.post(
        "/cash-handovers/{cash_handover}/acknowledgement",
        cash_handover_acknowledgements::store,
    );
    route.post("/cash-handovers/{cash_handover}/deposit", cash_deposits::store);

    route.get("/discounts", discounts::index);
    route.post("/discounts", discounts::store);
    route.get("/refunds", refunds::index);
    route.post("/refunds", refunds::store);
    route.get("/refunds/{refund}", refunds::show);
    route.post("/refunds/{refund}/approval", refund_approvals::store);
    route.post("/refunds/{refund}/payment", refund_payments::store);

    route.get("/mentors", mentors::index);
    route.post("/mentors", mentors::store);
    route.get("/mentor-assignments", mentor_assignments::index);
    route.post("/mentor-assignments", mentor_assignments::store);
    route.get(
        "/mentor-assignments/{mentor_assignment}/timesheets",
        mentor_timesheets::index,
    );
    route.post(
        "/mentor-assignments/{mentor_assignment}/timesheets",
        mentor_timesheets::store,
    );
    route.get("/mentor-payouts", mentor_payouts::index);
    route.post("/mentor-payouts", mentor_payouts::store);
    route.get("/mentor-payouts/{mentor_payout}", mentor_payouts::show);
    route.post("/mentor-payouts/{mentor_payout}/payment", mentor_payout_payments::store);

    route.get("/sales-agents", sales_agents::index);
    route.post("/sales-agents", sales_agents::store);
    route.get("/sales-targets", sales_targets::index);
    route.post("/sales-targets", sales_targets::store);
    route.get("/commission-payouts", commission_payouts::index);
    route.post("/commission-payouts", commission_payouts::store);
    route.post(
        "/commission-payouts/{commission_payout}/approval",
        commission_payout_approvals::store,
    );
    route.post(
        "/commission-payouts/{commission_payout}/payment",
        commission_payments::store,
    );

    route.get("/reports/collections", collection_reports::index);
    route.get("/reports/outstanding", outstanding_reports::index);
    route.get("/reports/uncollectable", uncollectable_reports::index);
}
