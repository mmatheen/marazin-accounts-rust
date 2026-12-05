use app::models::academy::{Batch, Enrolment, EnrolmentStatus, Payment, PaymentMethod, Refund, RefundBearer};
use app::models::{Basis, Location, TransactionType};
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::*;

#[laravel::test]
async fn a_refund_kept_as_credit_is_settled_with_a_credit_note(app: Application) {
    let academy = academy(&app).await;
    let enrolment = enrol(&app, &academy, &academy.student, &academy.batch).await;
    pay(&app, &academy, &enrolment, "2027-01-05", 3_500_000).await;

    app.post("/api/academy/refunds")
        .acting_as(&academy.admin)
        .json(json!({ "enrolment_id": enrolment.id, "amount_cents": 3_000_001, "settlement": "student_credit", "reason": "Too much" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["amount_cents"]);

    app.post("/api/academy/refunds")
        .acting_as(&academy.admin)
        .json(json!({
            "enrolment_id": enrolment.id,
            "amount_cents": 1_000_000,
            "admin_deduction_cents": 100_000,
            "settlement": "student_credit",
            "reason": "Switched to the weekend timetable",
        }))
        .await
        .assert_created()
        .assert_json(
            json!({ "approval_status": "approved", "credit_note_number": "MA-CN-0001", "borne_by": "company" }),
        );

    app.get(format!("/api/academy/students/{}", academy.student.id))
        .acting_as(&academy.admin)
        .await
        .assert_json(json!({ "credit_cents": 900_000 }));

    assert_eq!(balance("academy.deferred_revenue", Basis::Accrual).await, -2_100_000);
    assert_eq!(balance("academy.student_credit", Basis::Accrual).await, -900_000);
    assert_eq!(balance("academy.course_revenue", Basis::Cash).await, -2_100_000);
}

#[laravel::test]
async fn a_cash_refund_waits_for_approval_and_the_approver_picks_who_bears_it(app: Application) {
    let academy = academy(&app).await;
    let enrolment = enrol(&app, &academy, &academy.student, &academy.batch).await;
    pay(&app, &academy, &enrolment, "2027-01-05", 3_500_000).await;
    approval_rule(TransactionType::Refund, 0, "Head of Finance").await;
    let finance = user_with_role("Head of Finance").await;

    let mentor = app
        .post("/api/academy/mentors")
        .acting_as(&academy.admin)
        .json(json!({ "name": "Ahamed Nazeer", "kind": "contract" }))
        .await
        .json();
    let assignment = app
        .post("/api/academy/mentor-assignments")
        .acting_as(&academy.admin)
        .json(json!({ "batch_id": academy.batch.id, "mentor_id": mentor["id"], "model": "revenue_share", "rate_bps": 2500, "timing": "monthly" }))
        .await
        .json();

    let refund = app
        .post("/api/academy/refunds")
        .acting_as(&academy.admin)
        .json(json!({ "enrolment_id": enrolment.id, "amount_cents": 500_000, "settlement": "cash", "reason": "Missed the first month" }))
        .await;
    refund
        .assert_created()
        .assert_json(json!({ "approval_status": "pending", "credit_note_number": null }));
    let refund_id = refund.json()["id"].as_u64().unwrap();

    app.post(format!("/api/academy/refunds/{refund_id}/approval"))
        .acting_as(&finance)
        .json(json!({ "borne_by": "mentor", "mentor_assignment_id": 999 }))
        .await
        .assert_unprocessable();

    app.post(format!("/api/academy/refunds/{refund_id}/approval"))
        .acting_as(&finance)
        .json(json!({ "borne_by": "mentor", "mentor_assignment_id": assignment["id"] }))
        .await
        .assert_ok()
        .assert_json(json!({ "approval_status": "approved", "borne_by": "mentor", "settled_on": null }));

    assert_eq!(balance("academy.refunds_payable", Basis::Accrual).await, -500_000);

    app.post(format!("/api/academy/refunds/{refund_id}/payment"))
        .acting_as(&academy.admin)
        .json(json!({ "paid_on": "2027-01-10", "bank_account_id": academy.bank.id }))
        .await
        .assert_ok()
        .assert_json(json!({ "settled_on": "2027-01-10" }));

    let refund = Refund::find_or_fail(refund_id).await.unwrap();
    assert_eq!(refund.borne_by, Some(RefundBearer::Mentor));
    assert_eq!(balance("academy.refunds_payable", Basis::Accrual).await, 0);
    assert_eq!(account_balance(academy.bank.account_id, Basis::Cash).await, 3_000_000);
    assert_eq!(balance("academy.course_revenue", Basis::Cash).await, -2_500_000);
}

#[laravel::test]
async fn a_batch_transfer_moves_what_was_paid_as_credit(app: Application) {
    let academy = academy(&app).await;
    let enrolment = enrol(&app, &academy, &academy.student, &academy.batch).await;
    pay(&app, &academy, &enrolment, "2027-01-05", 2_000_000).await;

    let weekend = create!(Batch {
        course_id: academy.batch.course_id,
        code: "HND-SE-2027-03W",
        location_id: Location::find_or_fail(academy.batch.location_id).await.unwrap().id,
        starts_on: date("2027-03-01"),
        ends_on: date("2027-08-31"),
        revenue_months: 6,
    })
    .await
    .unwrap();

    app.post(format!("/api/academy/enrolments/{}/transfer", enrolment.id))
        .acting_as(&academy.admin)
        .json(json!({ "batch_id": academy.batch.id, "enrolled_on": "2027-02-20" }))
        .await
        .assert_unprocessable();

    app.post(format!("/api/academy/enrolments/{}/transfer", enrolment.id))
        .acting_as(&academy.admin)
        .json(json!({
            "batch_id": weekend.id,
            "enrolled_on": "2027-02-20",
            "deduction_cents": 100_000,
            "discount_cents": 200_000,
            "discount_description": "Goodwill for the timetable change",
        }))
        .await
        .assert_created()
        .assert_json(json!({
            "enrolment": { "batch_id": weekend.id, "status": "active", "transferred_from_id": enrolment.id },
            "invoice": { "number": "MA-INV-0002", "discount_cents": 200_000 },
            "balance_cents": 9_500_000 - 1_900_000 - 200_000,
        }));

    let old = Enrolment::find_or_fail(enrolment.id).await.unwrap();
    assert_eq!(old.status, EnrolmentStatus::Transferred);

    let credit_payment = Payment::query()
        .filter(Payment::method.eq(PaymentMethod::StudentCredit))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(credit_payment.amount_cents, 1_900_000);

    assert_eq!(balance("academy.student_credit", Basis::Accrual).await, 0);
    assert_eq!(
        balance("academy.pass_through_liability", Basis::Accrual).await,
        -500_000
    );
}
