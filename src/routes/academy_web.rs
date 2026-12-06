use laravel::prelude::*;

use crate::http::handlers::academy_web::{
    collections, courses, enrolments, mentors, pay, refunds, sales_agents, students,
};

/// The Academy's screens, mounted at `/academy` behind session authentication.
pub fn routes(route: &mut Router) {
    route.get("/students", students::index);
    route.post("/students", students::store);
    route.get("/students/{student}", students::show);
    route.patch("/students/{student}", students::update);

    route.post("/enrolments", enrolments::store);
    route.get("/enrolments/{enrolment}", enrolments::show);
    route.post("/enrolments/{enrolment}/dropout", enrolments::store_dropout);
    route.post("/enrolments/{enrolment}/transfer", enrolments::store_transfer);
    route.post("/payments", enrolments::store_payment);
    route.post("/discounts", enrolments::store_discount);
    route.post("/refunds", enrolments::store_refund);

    route.get("/courses", courses::index);
    route.post("/courses", courses::store);
    route.post("/batches", courses::store_batch);
    route.get("/batches/{batch}", courses::show_batch);

    route.get("/collections", collections::index);
    route.post("/cash-handovers", collections::store_handover);
    route.post(
        "/cash-handovers/{cash_handover}/acknowledgement",
        collections::store_acknowledgement,
    );
    route.post("/cash-handovers/{cash_handover}/deposit", collections::store_deposit);

    route.get("/refunds", refunds::index);
    route.post("/refunds/{refund}/approval", refunds::store_approval);
    route.post("/refunds/{refund}/payment", refunds::store_payment);

    route.get("/pay", pay::index);
    route.post("/mentor-payouts", pay::store_payout);
    route.post("/mentor-payouts/{mentor_payout}/payment", pay::store_payout_payment);
    route.post(
        "/mentor-assignments/{mentor_assignment}/timesheets",
        pay::store_timesheet,
    );
    route.post("/commission-payouts", pay::store_commission);
    route.post(
        "/commission-payouts/{commission_payout}/approval",
        pay::store_commission_approval,
    );
    route.post(
        "/commission-payouts/{commission_payout}/payment",
        pay::store_commission_payment,
    );

    route.get("/mentors", mentors::index);
    route.post("/mentors", mentors::store);
    route.post("/mentor-assignments", mentors::store_assignment);

    route.get("/sales-agents", sales_agents::index);
    route.post("/sales-agents", sales_agents::store);
    route.post("/sales-targets", sales_agents::store_target);
}
