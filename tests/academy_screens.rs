use app::actions::banking::{self, NewMoneyAccount};
use app::models::academy::{Batch, Enrolment, Payment, Student};
use app::models::{BusinessUnit, Location, MoneyAccount, MoneyAccountKind, Role, RoleAssignment, User};
use laravel::model::create;
use laravel::testing::prelude::*;

struct Setup {
    admin: User,
    bank: MoneyAccount,
}

async fn setup() -> laravel::Result<Setup> {
    let admin = User::factory().create().await?;
    let role = Role::first_where(Role::name.eq("Super admin")).await?.unwrap();
    create!(RoleAssignment {
        user_id: admin.id,
        role_id: role.id
    })
    .await?;
    let unit = BusinessUnit::first_where(BusinessUnit::code.eq("MA")).await?.unwrap();
    let bank = banking::open_account(NewMoneyAccount {
        business_unit_id: unit.id,
        kind: MoneyAccountKind::Bank,
        name: "Academy current account".into(),
        bank_name: None,
        account_number: None,
        currency: "LKR".into(),
        float_cents: 0,
        custodian_id: None,
    })
    .await?;

    Ok(Setup { admin, bank })
}

/// Sets up a course and batch and enrols a student through the screens' form routes, the way the pages post them.
async fn enrolled(app: &Application, s: &Setup) -> Enrolment {
    let unit = BusinessUnit::first_where(BusinessUnit::code.eq("MA"))
        .await
        .unwrap()
        .unwrap();
    let location = Location::first_where(Location::business_unit_id.eq(unit.id))
        .await
        .unwrap()
        .unwrap();

    app.post("/academy/courses")
        .acting_as(&s.admin)
        .json(json!({
            "code": "HND-SE",
            "name": "HND in Software Engineering",
            "duration_months": 6,
            "fees": [
                { "kind": "course", "label": "Tuition", "amount_cents": 9_000_000, "pass_through": false },
                { "kind": "registration", "label": "Pearson registration", "amount_cents": 500_000, "pass_through": true },
            ],
            "default_plan": [
                { "amount_cents": 2_000_000, "months_after_start": 0 },
                { "amount_cents": 7_500_000, "months_after_start": 1 },
            ],
        }))
        .await
        .assert_redirect();

    let course = app::models::academy::Course::query().first_or_fail().await.unwrap();
    app.post("/academy/batches")
        .acting_as(&s.admin)
        .json(json!({
            "course_id": course.id,
            "code": "HND-SE-2027-01",
            "location_id": location.id,
            "starts_on": "2027-01-01",
            "ends_on": "2027-06-30",
        }))
        .await
        .assert_redirect();
    let batch = Batch::query().first_or_fail().await.unwrap();

    app.post("/academy/students")
        .acting_as(&s.admin)
        .json(json!({ "name": "Nimal Silva", "phone": "+94771234567", "email_receipts": false }))
        .await
        .assert_redirect();
    let student = Student::query().first_or_fail().await.unwrap();

    app.post("/academy/enrolments")
        .acting_as(&s.admin)
        .json(json!({ "student_id": student.id, "batch_id": batch.id, "enrolled_on": "2027-01-01" }))
        .await
        .assert_redirect();

    Enrolment::query().first_or_fail().await.unwrap()
}

#[laravel::test]
async fn every_academy_screen_renders(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let _texts = laravel::sms::fake();
    let enrolment = enrolled(&app, &s).await;

    app.post("/academy/payments")
        .acting_as(&s.admin)
        .json(json!({
            "enrolment_id": enrolment.id,
            "received_on": "2027-01-05",
            "amount_cents": 2_000_000,
            "method": "bank_transfer",
            "bank_account_id": s.bank.id,
        }))
        .await
        .assert_redirect();
    assert_eq!(Payment::query().count().await?, 1);

    app.get("/academy/students")
        .acting_as(&s.admin)
        .await
        .assert_inertia()
        .component("Academy/Students/Index")
        .has_count("students.data", 1);
    app.get(format!("/academy/students/{}", enrolment.student_id))
        .acting_as(&s.admin)
        .await
        .assert_inertia()
        .component("Academy/Students/Show")
        .has_count("account.enrolments", 1)
        .has("batches");
    app.get(format!("/academy/enrolments/{}", enrolment.id))
        .acting_as(&s.admin)
        .await
        .assert_inertia()
        .component("Academy/Enrolments/Show")
        .has_count("account.installments", 2)
        .has_count("account.payments", 1)
        .has_count("bank_accounts", 1);
    app.get("/academy/courses")
        .acting_as(&s.admin)
        .await
        .assert_inertia()
        .component("Academy/Courses/Index")
        .has_count("courses", 1)
        .has_count("batches", 1);
    app.get(format!("/academy/batches/{}", enrolment.batch_id))
        .acting_as(&s.admin)
        .await
        .assert_inertia()
        .component("Academy/Batches/Show")
        .has_count("students", 1)
        .has_count("receipts", 1);
    app.get("/academy/collections")
        .acting_as(&s.admin)
        .await
        .assert_inertia()
        .component("Academy/Collections/Index")
        .has_count("payments.data", 1)
        .has_count("outstanding", 1)
        .has("handovers");
    app.get("/academy/collections?group=batch")
        .acting_as(&s.admin)
        .await
        .assert_inertia()
        .equals("group", "batch");
    app.get("/academy/refunds")
        .acting_as(&s.admin)
        .await
        .assert_inertia()
        .component("Academy/Refunds/Index");
    app.get("/academy/pay")
        .acting_as(&s.admin)
        .await
        .assert_inertia()
        .component("Academy/Pay/Index");
    app.get("/academy/mentors")
        .acting_as(&s.admin)
        .await
        .assert_inertia()
        .component("Academy/Mentors/Index");
    app.get("/academy/sales-agents")
        .acting_as(&s.admin)
        .await
        .assert_inertia()
        .component("Academy/SalesAgents/Index");
    Ok(())
}

#[laravel::test]
async fn screens_need_academy_access(app: Application) -> laravel::Result<()> {
    let stranger = User::factory().create().await?;

    app.get("/academy/students").await.assert_redirect();
    app.get("/academy/students")
        .acting_as(&stranger)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn a_rejected_payment_goes_back_to_the_form_with_the_reason(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let enrolment = enrolled(&app, &s).await;

    app.post("/academy/payments")
        .acting_as(&s.admin)
        .from(&format!("/academy/enrolments/{}", enrolment.id))
        .json(json!({
            "enrolment_id": enrolment.id,
            "received_on": "2027-01-05",
            "amount_cents": 2_000_000,
            "method": "bank_transfer",
            "bank_account_id": s.bank.id + 1000,
        }))
        // The headers an Inertia form visit sends with its JSON body.
        .header("x-inertia", "true")
        .header("accept", "text/html, application/xhtml+xml")
        .await
        .assert_redirect_back_with_errors(&["bank_account_id"]);
    assert_eq!(Payment::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn cash_is_handed_over_and_banked_from_the_collections_screen(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let _texts = laravel::sms::fake();
    let enrolment = enrolled(&app, &s).await;
    let cashier = User::factory().create().await?;
    let role = Role::first_where(Role::name.eq("Super admin")).await?.unwrap();
    create!(RoleAssignment {
        user_id: cashier.id,
        role_id: role.id
    })
    .await?;

    app.post("/academy/payments")
        .acting_as(&s.admin)
        .json(json!({
            "enrolment_id": enrolment.id,
            "received_on": "2027-01-05",
            "amount_cents": 1_500_000,
            "method": "cash",
        }))
        .await
        .assert_redirect();
    let payment = Payment::query().first_or_fail().await?;

    app.get("/academy/collections")
        .acting_as(&s.admin)
        .await
        .assert_inertia()
        .has_count("cash_with_me", 1);

    app.post("/academy/cash-handovers")
        .acting_as(&s.admin)
        .json(json!({ "payment_ids": [payment.id], "received_by": cashier.id, "denominations": { "5000": 3 } }))
        .await
        .assert_redirect();
    let handover = app::models::academy::CashHandover::query().first_or_fail().await?;

    app.post(format!("/academy/cash-handovers/{}/acknowledgement", handover.id))
        .acting_as(&cashier)
        .await
        .assert_redirect();
    app.post(format!("/academy/cash-handovers/{}/deposit", handover.id))
        .acting_as(&cashier)
        .json(json!({ "bank_account_id": s.bank.id, "deposited_on": "2027-01-06" }))
        .await
        .assert_redirect();

    let handover = app::models::academy::CashHandover::find_or_fail(handover.id).await?;
    assert_eq!(handover.bank_account_id, Some(s.bank.id));
    Ok(())
}
