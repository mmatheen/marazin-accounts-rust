use app::actions::academy::{installments, reminders, revenue};
use app::models::academy::{
    CustodyStatus, Discount, Enrolment, EnrolmentStatus, Installment, InstallmentStatus, Invoice, Payment,
};
use app::models::{ApprovalStatus, Basis, TransactionType};
use laravel::sms;
use laravel::testing::prelude::*;
use md5::{Digest, Md5};

use crate::support::*;

async fn installments_of(enrolment: &Enrolment) -> Vec<Installment> {
    let invoice = Invoice::first_where(Invoice::enrolment_id.eq(enrolment.id))
        .await
        .unwrap()
        .unwrap();

    Installment::query()
        .filter(Installment::invoice_id.eq(invoice.id))
        .order_by(Installment::sequence.asc())
        .get()
        .await
        .unwrap()
}

#[laravel::test]
async fn enrolling_bills_the_full_fee_with_the_courses_plan(app: Application) {
    let academy = academy(&app).await;

    app.post("/api/academy/enrolments")
        .acting_as(&academy.admin)
        .json(json!({ "student_id": academy.student.id, "batch_id": academy.batch.id, "enrolled_on": "2026-12-20" }))
        .await
        .assert_created()
        .assert_json(json!({
            "invoice": {
                "number": "MA-INV-0001",
                "gross_cents": 9_500_000,
                "pass_through_cents": 500_000,
                "revenue_cents": 9_000_000,
            },
            "installments": [
                { "sequence": 1, "due_on": "2027-01-01", "amount_cents": 2_000_000, "status": "scheduled" },
                { "sequence": 2, "due_on": "2027-02-01", "amount_cents": 1_500_000 },
            ],
            "balance_cents": 9_500_000,
        }))
        .assert_json_count_at("installments", 6);

    assert_eq!(
        entries("academy_installment_due").await,
        0,
        "instalments stay off the ledger until due"
    );
}

#[laravel::test]
async fn a_custom_plan_must_add_up_to_the_fee(app: Application) {
    let academy = academy(&app).await;

    app.post("/api/academy/enrolments")
        .acting_as(&academy.admin)
        .json(json!({
            "student_id": academy.student.id,
            "batch_id": academy.batch.id,
            "enrolled_on": "2026-12-20",
            "plan": [{ "amount_cents": 5_000_000, "months_after_start": 0 }],
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["plan"]);
}

#[laravel::test]
async fn a_bank_payment_must_go_to_one_of_the_academys_bank_accounts(app: Application) {
    let academy = academy(&app).await;
    let enrolment = enrol(&app, &academy, &academy.student, &academy.batch).await;

    app.post("/api/academy/payments")
        .acting_as(&academy.admin)
        .json(json!({
            "enrolment_id": enrolment.id,
            "received_on": "2027-01-05",
            "amount_cents": 2_000_000,
            "method": "bank_transfer",
            "bank_account_id": academy.bank.id + 1000,
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["bank_account_id"]);

    assert_eq!(Payment::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn a_payment_settles_the_oldest_instalments_and_posts_both_bases(app: Application) {
    let academy = academy(&app).await;
    let enrolment = enrol(&app, &academy, &academy.student, &academy.batch).await;
    let texts = sms::fake();

    let payment = pay(&app, &academy, &enrolment, "2027-01-05", 2_500_000).await;

    assert_eq!(payment["number"], "MA-RCT-0001");
    assert_eq!(payment["pass_through_cents"], 500_000);

    let schedule = installments_of(&enrolment).await;
    assert_eq!(
        (schedule[0].status, schedule[0].paid_cents),
        (InstallmentStatus::Paid, 2_000_000)
    );
    assert_eq!(
        (schedule[1].status, schedule[1].paid_cents),
        (InstallmentStatus::Due, 500_000)
    );
    assert_eq!(schedule[2].status, InstallmentStatus::Scheduled);

    assert_eq!(balance("academy.receivables", Basis::Accrual).await, 1_000_000);
    assert_eq!(balance("academy.deferred_revenue", Basis::Accrual).await, -3_000_000);
    assert_eq!(
        balance("academy.pass_through_liability", Basis::Accrual).await,
        -500_000
    );
    assert_eq!(balance("academy.course_revenue", Basis::Cash).await, -2_000_000);
    assert_eq!(balance("academy.pass_through_liability", Basis::Cash).await, -500_000);
    assert_eq!(account_balance(academy.bank.account_id, Basis::Cash).await, 2_500_000);

    texts.assert_sent_where(|text| {
        text.to() == "+94771234567" && text.text().contains("LKR 25,000.00") && text.text().contains("LKR 70,000.00")
    });
}

#[laravel::test]
async fn paying_more_than_the_invoice_leaves_credit(app: Application) {
    let academy = academy(&app).await;
    let enrolment = enrol(&app, &academy, &academy.student, &academy.batch).await;

    pay(&app, &academy, &enrolment, "2027-01-05", 9_600_000).await;

    app.get(format!("/api/academy/students/{}", academy.student.id))
        .acting_as(&academy.admin)
        .await
        .assert_ok()
        .assert_json(json!({ "credit_cents": 100_000, "enrolments": [{ "balance_cents": 0 }] }));

    assert_eq!(balance("academy.student_credit", Basis::Accrual).await, -100_000);
}

#[laravel::test]
async fn revenue_is_spread_over_the_batch_but_never_ahead_of_billing(app: Application) -> laravel::Result<()> {
    let academy = academy(&app).await;
    let enrolment = enrol(&app, &academy, &academy.student, &academy.batch).await;
    pay(&app, &academy, &enrolment, "2027-01-05", 2_500_000).await;

    revenue::recognise_all(date("2027-01-31")).await?;
    assert_eq!(balance("academy.course_revenue", Basis::Accrual).await, -1_500_000);

    revenue::recognise_all(date("2027-01-31")).await?;
    assert_eq!(
        balance("academy.course_revenue", Basis::Accrual).await,
        -1_500_000,
        "re-running changes nothing"
    );

    revenue::recognise_all(date("2027-03-31")).await?;
    assert_eq!(
        balance("academy.course_revenue", Basis::Accrual).await,
        -3_000_000,
        "capped at what was billed"
    );

    installments::post_all_due(date("2027-03-01")).await?;
    revenue::recognise_all(date("2027-03-31")).await?;
    assert_eq!(balance("academy.course_revenue", Basis::Accrual).await, -4_500_000);
    assert_eq!(balance("academy.deferred_revenue", Basis::Accrual).await, 0);

    Ok(())
}

#[laravel::test]
async fn a_dropouts_remaining_balance_is_flagged_but_not_posted(app: Application) {
    let academy = academy(&app).await;
    let enrolment = enrol(&app, &academy, &academy.student, &academy.batch).await;
    pay(&app, &academy, &enrolment, "2027-01-05", 2_000_000).await;

    app.post(format!("/api/academy/enrolments/{}/dropout", enrolment.id))
        .acting_as(&academy.admin)
        .json(json!({ "dropped_on": "2027-02-15", "reason": "Moved abroad" }))
        .await
        .assert_ok()
        .assert_json(json!({ "enrolment": { "status": "dropped", "uncollectable_cents": 7_500_000 } }));

    let schedule = installments_of(&enrolment).await;
    assert!(
        schedule[1..]
            .iter()
            .all(|installment| installment.status == InstallmentStatus::Uncollectable)
    );
    assert_eq!(balance("academy.receivables", Basis::Accrual).await, 0);

    app.get("/api/academy/reports/uncollectable")
        .acting_as(&academy.admin)
        .await
        .assert_ok()
        .assert_json(json!([{ "enrolment_id": enrolment.id, "uncollectable_cents": 7_500_000 }]));

    assert_eq!(installments::post_all_due(date("2027-06-30")).await.unwrap(), 0);
}

#[laravel::test]
async fn a_discount_no_rule_covers_comes_off_the_last_instalment(app: Application) {
    let academy = academy(&app).await;
    let enrolment = enrol(&app, &academy, &academy.student, &academy.batch).await;

    app.post("/api/academy/discounts")
        .acting_as(&academy.admin)
        .json(json!({ "enrolment_id": enrolment.id, "kind": "consultation_credit", "description": "", "amount_cents": 50_000 }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["description"]);

    app.post("/api/academy/discounts")
        .acting_as(&academy.admin)
        .json(json!({
            "enrolment_id": enrolment.id,
            "kind": "consultation_credit",
            "description": "LKR 500 consultation fee paid at enquiry",
            "amount_cents": 50_000,
        }))
        .await
        .assert_created()
        .assert_json(json!({ "approval_status": "approved" }));

    let schedule = installments_of(&enrolment).await;
    assert_eq!(schedule[5].amount_cents, 1_450_000);

    let invoice = Invoice::first_where(Invoice::enrolment_id.eq(enrolment.id))
        .await
        .unwrap()
        .unwrap();
    assert_eq!((invoice.discount_cents, invoice.revenue_cents), (50_000, 8_950_000));
}

#[laravel::test]
async fn a_discount_above_the_limit_waits_for_its_approver(app: Application) {
    let academy = academy(&app).await;
    let enrolment = enrol(&app, &academy, &academy.student, &academy.batch).await;
    approval_rule(TransactionType::Discount, 5_000, "Management").await;
    let ceo = user_with_role("Management").await;

    app.post("/api/academy/discounts")
        .acting_as(&academy.admin)
        .json(json!({ "enrolment_id": enrolment.id, "kind": "scholarship", "description": "Merit", "amount_cents": 99_000_000 }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["amount_cents"]);

    let response = app
        .post("/api/academy/discounts")
        .acting_as(&academy.admin)
        .json(json!({ "enrolment_id": enrolment.id, "kind": "scholarship", "description": "Merit", "amount_cents": 1_000_000 }))
        .await;
    response
        .assert_created()
        .assert_json(json!({ "approval_status": "pending" }));
    let request_id = response.json()["approval_request_id"].as_u64().unwrap();

    assert_eq!(installments_of(&enrolment).await[5].amount_cents, 1_500_000);

    app.post(format!("/api/approvals/{request_id}/approve"))
        .acting_as(&ceo)
        .await
        .assert_ok();

    let discount = Discount::first_where(Discount::enrolment_id.eq(enrolment.id))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(discount.approval_status, ApprovalStatus::Approved);
    assert_eq!(installments_of(&enrolment).await[5].amount_cents, 500_000);
}

#[laravel::test]
async fn onsite_cash_is_tracked_from_the_desk_to_the_bank(app: Application) {
    let academy = academy(&app).await;
    let enrolment = enrol(&app, &academy, &academy.student, &academy.batch).await;
    let accounts = user_with_role("Accounts executive").await;

    let receipt = app
        .post("/api/academy/payments")
        .acting_as(&academy.admin)
        .json(json!({ "enrolment_id": enrolment.id, "received_on": "2027-01-02", "amount_cents": 2_000_000, "method": "cash" }))
        .await;
    receipt
        .assert_created()
        .assert_json(json!({ "custody_status": "with_admin" }));
    let payment_id = receipt.json()["id"].as_u64().unwrap();

    app.post("/api/academy/cash-handovers")
        .acting_as(&academy.admin)
        .json(json!({ "payment_ids": [payment_id], "received_by": accounts.id, "denominations": { "5000": 3 } }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["denominations"]);

    let handover = app
        .post("/api/academy/cash-handovers")
        .acting_as(&academy.admin)
        .json(json!({ "payment_ids": [payment_id], "received_by": accounts.id, "denominations": { "5000": 3, "1000": 5 } }))
        .await;
    handover.assert_created();
    let handover_id = handover.json()["id"].as_u64().unwrap();

    app.post(format!("/api/academy/cash-handovers/{handover_id}/deposit"))
        .acting_as(&accounts)
        .json(json!({ "bank_account_id": academy.bank.id, "deposited_on": "2027-01-03" }))
        .await
        .assert_unprocessable();

    app.post(format!("/api/academy/cash-handovers/{handover_id}/acknowledgement"))
        .acting_as(&academy.admin)
        .await
        .assert_forbidden();

    app.post(format!("/api/academy/cash-handovers/{handover_id}/acknowledgement"))
        .acting_as(&accounts)
        .await
        .assert_ok();

    app.post(format!("/api/academy/cash-handovers/{handover_id}/deposit"))
        .acting_as(&accounts)
        .json(json!({ "bank_account_id": academy.bank.id, "deposited_on": "2027-01-03", "reference": "DEP-889" }))
        .await
        .assert_ok();

    let payment = Payment::find_or_fail(payment_id).await.unwrap();
    assert_eq!(payment.custody_status, Some(CustodyStatus::Deposited));
    assert_eq!(balance("academy.cash_on_hand", Basis::Cash).await, 0);
    assert_eq!(account_balance(academy.bank.account_id, Basis::Cash).await, 2_000_000);
}

fn with_payhere() -> Application {
    app::testing::configure()
        .with_envs([
            ("PAYHERE_MERCHANT_ID", "1211149"),
            ("PAYHERE_MERCHANT_SECRET", "s3cret"),
        ])
        .create()
}

fn payhere_signature(order_id: &str, amount: &str, status: &str) -> String {
    let upper_md5 = |text: &str| {
        Md5::digest(text.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02X}"))
            .collect::<String>()
    };

    upper_md5(&format!("1211149{order_id}{amount}LKR{status}{}", upper_md5("s3cret")))
}

#[laravel::test(app = with_payhere)]
async fn payhere_payments_match_the_invoice_once(app: Application) {
    let academy = academy(&app).await;
    let enrolment = enrol(&app, &academy, &academy.student, &academy.batch).await;
    let notice = |signature: String| {
        [
            ("merchant_id", "1211149".to_owned()),
            ("order_id", "MA-INV-0001".to_owned()),
            ("payment_id", "320025071278".to_owned()),
            ("payhere_amount", "20000.00".to_owned()),
            ("payhere_currency", "LKR".to_owned()),
            ("status_code", "2".to_owned()),
            ("md5sig", signature),
        ]
    };

    app.post("/api/academy/payhere/notify")
        .form(notice("forged".to_owned()))
        .await
        .assert_forbidden();

    for _ in 0..2 {
        app.post("/api/academy/payhere/notify")
            .form(notice(payhere_signature("MA-INV-0001", "20000.00", "2")))
            .await
            .assert_ok();
    }

    let payments = Payment::query()
        .filter(Payment::enrolment_id.eq(enrolment.id))
        .get()
        .await
        .unwrap();
    assert_eq!(payments.len(), 1);
    assert_eq!(payments[0].amount_cents, 2_000_000);
    assert_eq!(installments_of(&enrolment).await[0].status, InstallmentStatus::Paid);
    assert_eq!(balance("academy.payhere_clearing", Basis::Cash).await, 2_000_000);
}

#[laravel::test]
async fn reminders_go_out_once_before_an_instalment_is_due(app: Application) -> laravel::Result<()> {
    let academy = academy(&app).await;
    let enrolment = enrol(&app, &academy, &academy.student, &academy.batch).await;
    pay(&app, &academy, &enrolment, "2026-12-20", 2_000_000).await;
    let texts = sms::fake();

    assert_eq!(reminders::send(date("2027-01-29")).await?, 1);
    assert_eq!(reminders::send(date("2027-01-30")).await?, 0);

    texts.assert_sent_where(|text| text.text().contains("LKR 15,000.00") && text.text().contains("1 February 2027"));

    Ok(())
}

#[laravel::test]
async fn the_outstanding_report_splits_due_from_still_to_come(app: Application) -> laravel::Result<()> {
    let academy = academy(&app).await;
    let enrolment = enrol(&app, &academy, &academy.student, &academy.batch).await;
    installments::post_all_due(date("2027-02-01")).await?;
    pay(&app, &academy, &enrolment, "2027-02-02", 2_000_000).await;

    app.get("/api/academy/reports/outstanding?group=batch")
        .acting_as(&academy.admin)
        .await
        .assert_ok()
        .assert_json(json!([{ "name": "HND-SE-2027-01", "due_cents": 1_500_000, "not_yet_due_cents": 6_000_000 }]));

    assert_eq!(
        Enrolment::find_or_fail(enrolment.id).await?.status,
        EnrolmentStatus::Active
    );

    Ok(())
}
