use app::actions::banking::{self, NewMoneyAccount};
use app::models::academy::{Batch, Course, Enrolment, Student};
use app::models::{
    AccountMapping, ApprovalRule, ApprovalRuleLevel, Basis, BusinessUnit, JournalEntry, JournalLine, Location,
    MoneyAccount, MoneyAccountKind, Role, RoleAssignment, TransactionType, User,
};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::civil::Date;

pub struct Academy {
    pub admin: User,
    pub batch: Batch,
    pub student: Student,
    pub bank: MoneyAccount,
}

pub fn date(text: &str) -> Date {
    text.parse().unwrap()
}

pub async fn unit() -> BusinessUnit {
    BusinessUnit::first_where(BusinessUnit::code.eq("MA"))
        .await
        .unwrap()
        .unwrap()
}

/// A user holding `role` across the company.
pub async fn user_with_role(role: &str) -> User {
    let user = User::factory().create().await.unwrap();
    let role = Role::first_where(Role::name.eq(role)).await.unwrap().unwrap();

    create!(RoleAssignment {
        user_id: user.id,
        role_id: role.id
    })
    .await
    .unwrap();

    user
}

/// A course of LKR 90,000 tuition plus a LKR 5,000 Pearson registration held for the awarding
/// body, billed as LKR 20,000 then LKR 15,000 × 5; a six-month batch from January 2027; a student.
pub async fn academy(app: &Application) -> Academy {
    let admin = user_with_role("Super admin").await;
    let unit = unit().await;
    let location = Location::first_where(Location::business_unit_id.eq(unit.id))
        .await
        .unwrap()
        .unwrap();

    let course = app
        .post("/api/academy/courses")
        .acting_as(&admin)
        .json(json!({
            "code": "HND-SE",
            "name": "HND in Software Engineering",
            "duration_months": 6,
            "fees": [
                { "kind": "course", "label": "Course fee", "amount_cents": 9_000_000 },
                { "kind": "registration", "label": "Pearson registration", "amount_cents": 500_000, "pass_through": true },
            ],
            "default_plan": [
                { "amount_cents": 2_000_000, "months_after_start": 0 },
                { "amount_cents": 1_500_000, "months_after_start": 1 },
                { "amount_cents": 1_500_000, "months_after_start": 2 },
                { "amount_cents": 1_500_000, "months_after_start": 3 },
                { "amount_cents": 1_500_000, "months_after_start": 4 },
                { "amount_cents": 1_500_000, "months_after_start": 5 },
            ],
        }))
        .await;
    course.assert_created();
    let course = Course::find_or_fail(course.json()["id"].as_u64().unwrap())
        .await
        .unwrap();

    let batch = app
        .post("/api/academy/batches")
        .acting_as(&admin)
        .json(json!({
            "course_id": course.id,
            "code": "HND-SE-2027-01",
            "location_id": location.id,
            "starts_on": "2027-01-01",
            "ends_on": "2027-06-30",
        }))
        .await;
    batch.assert_created();
    let batch = Batch::find_or_fail(batch.json()["id"].as_u64().unwrap()).await.unwrap();

    let student = app
        .post("/api/academy/students")
        .acting_as(&admin)
        .json(json!({ "name": "Fathima Rizna", "phone": "+94771234567" }))
        .await;
    student.assert_created();
    let student = Student::find_or_fail(student.json()["id"].as_u64().unwrap())
        .await
        .unwrap();

    let bank = banking::open_account(NewMoneyAccount {
        business_unit_id: unit.id,
        kind: MoneyAccountKind::Bank,
        name: "Academy current account".into(),
        bank_name: Some("Commercial Bank".into()),
        account_number: None,
        currency: "LKR".into(),
        float_cents: 0,
        custodian_id: None,
    })
    .await
    .unwrap();

    Academy {
        admin,
        batch,
        student,
        bank,
    }
}

pub async fn enrol(app: &Application, academy: &Academy, student: &Student, batch: &Batch) -> Enrolment {
    let response = app
        .post("/api/academy/enrolments")
        .acting_as(&academy.admin)
        .json(json!({ "student_id": student.id, "batch_id": batch.id, "enrolled_on": "2026-12-20" }))
        .await;
    response.assert_created();

    Enrolment::find_or_fail(response.json()["enrolment"]["id"].as_u64().unwrap())
        .await
        .unwrap()
}

pub async fn pay(
    app: &Application,
    academy: &Academy,
    enrolment: &Enrolment,
    on: &str,
    cents: i64,
) -> serde_json::Value {
    let response = app
        .post("/api/academy/payments")
        .acting_as(&academy.admin)
        .json(json!({
            "enrolment_id": enrolment.id,
            "received_on": on,
            "amount_cents": cents,
            "method": "bank_transfer",
            "bank_account_id": academy.bank.id,
        }))
        .await;
    response.assert_created();

    response.json()
}

/// A one-level approval rule for `transaction_type` from `min_rupees` up, signed off by `role`.
pub async fn approval_rule(transaction_type: TransactionType, min_rupees: i64, role: &str) {
    let unit = unit().await;
    let role = Role::first_where(Role::name.eq(role)).await.unwrap().unwrap();

    let rule = create!(ApprovalRule {
        transaction_type,
        business_unit_id: unit.id,
        min_amount: Decimal::from(min_rupees),
        is_active: true,
    })
    .await
    .unwrap();

    create!(ApprovalRuleLevel {
        approval_rule_id: rule.id,
        level: 1,
        role_id: role.id
    })
    .await
    .unwrap();
}

/// The Academy's balance on a ledger key (debits less credits) as an accrual or cash report sees it.
pub async fn balance(key: &str, basis: Basis) -> i64 {
    let unit = unit().await;
    let mapping = AccountMapping::query()
        .filter(AccountMapping::key.eq(key))
        .filter(AccountMapping::business_unit_id.is_null() | AccountMapping::business_unit_id.eq(unit.id))
        .first()
        .await
        .unwrap()
        .unwrap();

    account_balance(mapping.account_id, basis).await
}

pub async fn account_balance(account_id: u64, basis: Basis) -> i64 {
    let unit = unit().await;
    let entry_ids = JournalEntry::query()
        .filter(JournalEntry::business_unit_id.eq(unit.id))
        .filter(JournalEntry::basis.is_in(basis.included()))
        .filter(JournalEntry::posted_at.is_not_null())
        .pluck(JournalEntry::id)
        .await
        .unwrap();
    let lines = JournalLine::query()
        .filter(JournalLine::journal_entry_id.is_in(entry_ids))
        .filter(JournalLine::account_id.eq(account_id))
        .get()
        .await
        .unwrap();

    lines.iter().map(|line| line.debit_cents - line.credit_cents).sum()
}

pub async fn entries(source_type: &str) -> u64 {
    JournalEntry::query()
        .filter(JournalEntry::source_type.eq(source_type))
        .count()
        .await
        .unwrap()
}
