use app::models::academy::{CommissionPayout, MentorPayout, Refund};
use app::models::{ApprovalStatus, Basis, TransactionType};
use laravel::testing::prelude::*;

use crate::support::*;

async fn mentor(app: &Application, academy: &Academy, kind: &str, assignment: serde_json::Value) -> u64 {
    let mentor = app
        .post("/api/academy/mentors")
        .acting_as(&academy.admin)
        .json(json!({ "name": "Ahamed Nazeer", "kind": kind }))
        .await
        .json();

    let mut assignment = assignment;
    assignment["batch_id"] = json!(academy.batch.id);
    assignment["mentor_id"] = mentor["id"].clone();

    let response = app
        .post("/api/academy/mentor-assignments")
        .acting_as(&academy.admin)
        .json(assignment)
        .await;
    response.assert_created();

    response.json()["id"].as_u64().unwrap()
}

async fn payout(app: &Application, academy: &Academy, assignment: u64, through: &str) -> serde_json::Value {
    let response = app
        .post("/api/academy/mentor-payouts")
        .acting_as(&academy.admin)
        .json(json!({ "mentor_assignment_id": assignment, "through_on": through }))
        .await;
    response.assert_created();

    response.json()
}

#[laravel::test]
async fn a_revenue_share_pays_on_net_collections_to_date(app: Application) {
    let academy = academy(&app).await;
    let enrolment = enrol(&app, &academy, &academy.student, &academy.batch).await;
    let assignment = mentor(
        &app,
        &academy,
        "contract",
        json!({ "model": "revenue_share", "rate_bps": 2500, "timing": "monthly" }),
    )
    .await;
    pay(&app, &academy, &enrolment, "2027-01-05", 3_500_000).await;

    let first = payout(&app, &academy, assignment, "2027-01-31").await;
    assert_eq!(first["amount_cents"], 750_000);
    assert_eq!(first["approval_status"], "approved");
    assert_eq!(first["statement"]["collections_cents"], 3_000_000);
    assert_eq!(balance("academy.mentor_expense", Basis::Accrual).await, 750_000);

    app.post(format!("/api/academy/mentor-payouts/{}/payment", first["id"]))
        .acting_as(&academy.admin)
        .json(json!({ "bank_account_id": academy.bank.id, "paid_on": "2027-02-01" }))
        .await
        .assert_ok();
    assert_eq!(balance("academy.mentor_payable", Basis::Accrual).await, 0);
    assert_eq!(balance("academy.mentor_expense", Basis::Cash).await, 750_000);

    app.post("/api/academy/refunds")
        .acting_as(&academy.admin)
        .json(json!({ "enrolment_id": enrolment.id, "amount_cents": 1_000_000, "settlement": "student_credit", "reason": "Fee waiver" }))
        .await
        .assert_created();
    pay(&app, &academy, &enrolment, "2027-02-02", 1_500_000).await;

    let second = payout(&app, &academy, assignment, "2027-02-28").await;
    assert_eq!(second["statement"]["refunds_cents"], 1_000_000);
    assert_eq!(second["earned_to_date_cents"], 875_000);
    assert_eq!(second["amount_cents"], 125_000);
}

#[laravel::test]
async fn a_refund_the_mentor_bears_comes_off_their_next_payout(app: Application) {
    let academy = academy(&app).await;
    let enrolment = enrol(&app, &academy, &academy.student, &academy.batch).await;
    let assignment = mentor(
        &app,
        &academy,
        "contract",
        json!({ "model": "revenue_share", "rate_bps": 2500, "timing": "monthly" }),
    )
    .await;
    pay(&app, &academy, &enrolment, "2027-01-05", 3_500_000).await;
    approval_rule(TransactionType::Refund, 0, "Head of Finance").await;
    let finance = user_with_role("Head of Finance").await;

    let refund = app
        .post("/api/academy/refunds")
        .acting_as(&academy.admin)
        .json(json!({ "enrolment_id": enrolment.id, "amount_cents": 400_000, "settlement": "student_credit", "reason": "Mentor missed sessions" }))
        .await
        .json();
    app.post(format!("/api/academy/refunds/{}/approval", refund["id"]))
        .acting_as(&finance)
        .json(json!({ "borne_by": "mentor", "mentor_assignment_id": assignment }))
        .await
        .assert_ok();

    let payout = payout(&app, &academy, assignment, "2027-01-31").await;
    assert_eq!(payout["gross_cents"], 650_000);
    assert_eq!(payout["refunds_deducted_cents"], 400_000);
    assert_eq!(payout["amount_cents"], 250_000);

    let refund = Refund::find_or_fail(refund["id"].as_u64().unwrap()).await.unwrap();
    assert_eq!(refund.mentor_payout_id, payout["id"].as_u64());
}

#[laravel::test]
async fn hourly_mentors_are_paid_for_approved_hours_and_staff_through_payroll(app: Application) {
    let academy = academy(&app).await;
    let assignment = mentor(&app, &academy, "staff", json!({ "model": "hourly", "amount_cents": 200_000, "timing": "monthly", "sessions_from": 1, "sessions_to": 14 })).await;

    app.post(format!("/api/academy/mentor-assignments/{assignment}/timesheets"))
        .acting_as(&academy.admin)
        .json(json!({ "worked_on": "2026-12-01", "minutes": 90 }))
        .await
        .assert_created()
        .assert_json(json!({ "approval_status": "approved" }));

    let payout = payout(&app, &academy, assignment, "2026-12-31").await;
    assert_eq!(payout["amount_cents"], 300_000);
    assert_eq!(payout["channel"], "payroll");

    app.post(format!("/api/academy/mentor-payouts/{}/payment", payout["id"]))
        .acting_as(&academy.admin)
        .json(json!({ "bank_account_id": academy.bank.id, "paid_on": "2027-01-01" }))
        .await
        .assert_unprocessable();

    let stored = MentorPayout::find_or_fail(payout["id"].as_u64().unwrap())
        .await
        .unwrap();
    assert_eq!(stored.approval_status, ApprovalStatus::Approved);
    assert_eq!(
        balance("academy.mentor_expense", Basis::Accrual).await,
        0,
        "payroll books staff mentor pay"
    );
}

#[laravel::test]
async fn management_approves_the_final_commission(app: Application) {
    let academy = academy(&app).await;
    approval_rule(TransactionType::Commission, 0, "Management").await;
    let ceo = user_with_role("Management").await;

    let agent = app
        .post("/api/academy/sales-agents")
        .acting_as(&academy.admin)
        .json(json!({ "name": "Rifkan" }))
        .await
        .json();
    let enrolment = app
        .post("/api/academy/enrolments")
        .acting_as(&academy.admin)
        .json(json!({
            "student_id": academy.student.id,
            "batch_id": academy.batch.id,
            "sales_agent_id": agent["id"],
            "enrolled_on": "2026-12-20",
        }))
        .await
        .json();
    let enrolment = app::models::academy::Enrolment::find_or_fail(enrolment["enrolment"]["id"].as_u64().unwrap())
        .await
        .unwrap();
    pay(&app, &academy, &enrolment, "2027-01-05", 3_500_000).await;

    let target = app
        .post("/api/academy/sales-targets")
        .acting_as(&academy.admin)
        .json(json!({
            "sales_agent_id": agent["id"],
            "starts_on": "2027-01-01",
            "ends_on": "2027-01-31",
            "target_cents": 2_000_000,
            "base_rate_bps": 500,
            "bonus_rate_bps": 1000,
        }))
        .await
        .json();

    let commission = app
        .post("/api/academy/commission-payouts")
        .acting_as(&academy.admin)
        .json(json!({ "sales_target_id": target["id"] }))
        .await;
    commission
        .assert_created()
        .assert_json(json!({ "collected_cents": 3_000_000, "achievement_bps": 15000, "suggested_cents": 300_000, "approval_status": "pending" }));
    let commission_id = commission.json()["id"].as_u64().unwrap();

    app.post(format!("/api/academy/commission-payouts/{commission_id}/approval"))
        .acting_as(&ceo)
        .json(json!({ "approved_cents": 250_000, "note": "Two enrolments came from walk-ins" }))
        .await
        .assert_ok()
        .assert_json(json!({ "approval_status": "approved", "approved_cents": 250_000 }));

    assert_eq!(balance("academy.commission_expense", Basis::Accrual).await, 250_000);

    app.post(format!("/api/academy/commission-payouts/{commission_id}/payment"))
        .acting_as(&academy.admin)
        .json(json!({ "bank_account_id": academy.bank.id, "paid_on": "2027-02-05" }))
        .await
        .assert_ok();

    let commission = CommissionPayout::find_or_fail(commission_id).await.unwrap();
    assert!(commission.paid_on.is_some());
    assert_eq!(balance("academy.commission_payable", Basis::Accrual).await, 0);
}
