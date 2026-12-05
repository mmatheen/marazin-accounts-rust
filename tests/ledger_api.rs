use app::actions::ledger::{self, Line, Posting};
use app::approvals;
use app::models::{
    Account, ApprovalRequest, ApprovalRule, ApprovalRuleLevel, BusinessUnit, EntryStatus, JournalEntry, LedgerPeriod,
    Location, Role, RoleAssignment, TransactionType, User,
};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

async fn software() -> BusinessUnit {
    BusinessUnit::first_where(BusinessUnit::code.eq("SW"))
        .await
        .unwrap()
        .unwrap()
}

async fn online() -> Location {
    Location::first_where(Location::name.eq("Online"))
        .await
        .unwrap()
        .unwrap()
}

async fn user_with(role: &str, unit: Option<u64>) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    let role = Role::first_where(Role::name.eq(role)).await?.unwrap();

    let mut assignment = RoleAssignment::create().user_id(user.id).role_id(role.id);
    if let Some(unit) = unit {
        assignment = assignment.business_unit_id(unit);
    }
    assignment.await?;

    Ok(user)
}

async fn require_approval(transaction_type: TransactionType, unit: u64, role: &str) -> laravel::Result<()> {
    let role = Role::first_where(Role::name.eq(role)).await?.unwrap();
    let rule = create!(ApprovalRule {
        transaction_type,
        business_unit_id: unit,
        min_amount: Decimal::from(0),
        is_active: true,
    })
    .await?;
    create!(ApprovalRuleLevel {
        approval_rule_id: rule.id,
        level: 1,
        role_id: role.id
    })
    .await?;

    Ok(())
}

async fn journal(unit: &BusinessUnit, debit: i64, credit: i64) -> serde_json::Value {
    let bank = Account::by_code("1200").await.unwrap();
    let capital = Account::by_code("3100").await.unwrap();

    json!({
        "business_unit_id": unit.id,
        "location_id": online().await.id,
        "entry_date": "2027-04-02",
        "memo": "Capital introduced",
        "lines": [
            { "account_id": bank.id, "debit_cents": debit },
            { "account_id": capital.id, "credit_cents": credit, "description": "Share capital" },
        ],
    })
}

#[laravel::test]
async fn guests_and_users_without_ledger_access_are_refused(app: Application) -> laravel::Result<()> {
    app.get("/api/trial-balance")
        .json(json!({}))
        .await
        .assert_unauthorized();

    let payroll = user_with("Payroll officer", None).await?;
    app.get("/api/journal-entries")
        .acting_as(&payroll)
        .await
        .assert_forbidden();
    app.post("/api/journal-entries")
        .acting_as(&payroll)
        .json(journal(&software().await, 100, 100).await)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn a_manual_journal_without_an_approval_rule_posts_at_once(app: Application) -> laravel::Result<()> {
    let unit = software().await;
    let clerk = user_with("Accounts executive", Some(unit.id)).await?;

    app.post("/api/journal-entries")
        .acting_as(&clerk)
        .json(journal(&unit, 500_000, 500_000).await)
        .await
        .assert_created()
        .assert_json(json!({ "status": "posted", "number": "SW-JV-0001", "lines": [{ "debit_cents": 500_000 }] }));

    app.get(format!("/api/trial-balance?business_unit_id={}&to=2027-04-30", unit.id))
        .acting_as(&clerk)
        .await
        .assert_ok()
        .assert_json(json!({ "debit_cents": 500_000, "credit_cents": 500_000 }));

    Ok(())
}

#[laravel::test]
async fn a_manual_journal_waits_for_its_approval(app: Application) -> laravel::Result<()> {
    let unit = software().await;
    require_approval(TransactionType::ManualJournal, unit.id, "Head of Finance").await?;
    let clerk = user_with("Accounts executive", Some(unit.id)).await?;
    let finance = user_with("Head of Finance", None).await?;

    app.post("/api/journal-entries")
        .acting_as(&clerk)
        .json(journal(&unit, 1_000, 1_000).await)
        .await
        .assert_created()
        .assert_json(json!({ "status": "draft", "number": null }));

    let entry = JournalEntry::query().first().await?.unwrap();
    let request = ApprovalRequest::first_where(ApprovalRequest::subject_id.eq(entry.id))
        .await?
        .unwrap();
    approvals::approve(&finance, request.id).await?;

    let entry = entry.fresh().await?.unwrap();
    assert_eq!(entry.status, EntryStatus::Posted);
    assert_eq!(entry.number.as_deref(), Some("SW-JV-0001"));
    app.assert_database_has(
        "audit_logs",
        json!({ "action": "journal_entry.posted", "auditable_id": entry.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn unbalanced_manual_journals_are_unprocessable(app: Application) -> laravel::Result<()> {
    let unit = software().await;
    let clerk = user_with("Accounts executive", Some(unit.id)).await?;

    app.post("/api/journal-entries")
        .acting_as(&clerk)
        .json(journal(&unit, 1_000, 900).await)
        .await
        .assert_unprocessable();

    app.post("/api/journal-entries")
        .acting_as(&clerk)
        .json(json!({ "business_unit_id": unit.id, "memo": "x", "lines": [] }))
        .await
        .assert_invalid(&["location_id", "entry_date", "lines"]);

    assert_eq!(JournalEntry::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn reversals_post_once_approved(app: Application) -> laravel::Result<()> {
    let unit = software().await;
    let clerk = user_with("Accounts executive", Some(unit.id)).await?;
    let entry = ledger::post(
        Posting::new(unit.id, online().await.id, date(2027, 4, 2), "test", "Fee")
            .line(Line::debit("billing.receivables", 300))
            .line(Line::credit("billing.revenue.project", 300)),
    )
    .await?;

    app.post(format!("/api/journal-entries/{}/reversal", entry.id))
        .acting_as(&clerk)
        .json(json!({ "entry_date": "2027-04-10", "memo": "Billed twice" }))
        .await
        .assert_created()
        .assert_json(json!({ "status": "approved" }));

    let reversal = JournalEntry::first_where(JournalEntry::reversal_of_id.eq(entry.id))
        .await?
        .unwrap();
    assert_eq!(reversal.entry_date, date(2027, 4, 10));
    assert_eq!(reversal.memo, "Billed twice");

    Ok(())
}

#[laravel::test]
async fn closing_needs_approve_rights_and_reopening_needs_approval(app: Application) -> laravel::Result<()> {
    let unit = software().await;
    require_approval(TransactionType::PeriodReopen, unit.id, "Management").await?;
    let clerk = user_with("Accounts executive", Some(unit.id)).await?;
    let finance = user_with("Head of Finance", None).await?;
    let ceo = user_with("Management", None).await?;
    let body = json!({ "business_unit_id": unit.id, "month": "2027-04-01" });

    app.post("/api/period-closes")
        .acting_as(&clerk)
        .json(body.clone())
        .await
        .assert_forbidden();
    app.post("/api/period-closes")
        .acting_as(&finance)
        .json(body)
        .await
        .assert_created();

    app.post("/api/journal-entries")
        .acting_as(&clerk)
        .json(journal(&unit, 100, 100).await)
        .await
        .assert_unprocessable();

    let period = LedgerPeriod::query().first().await?.unwrap();
    app.delete(format!("/api/period-closes/{}", period.id))
        .acting_as(&finance)
        .json(json!({}))
        .await
        .assert_status(202);
    assert!(period.fresh().await?.unwrap().is_closed());

    let request = ApprovalRequest::first_where(ApprovalRequest::subject_type.eq("ledger_period"))
        .await?
        .unwrap();
    approvals::approve(&ceo, request.id).await?;
    assert!(!period.fresh().await?.unwrap().is_closed());

    Ok(())
}

#[laravel::test]
async fn only_finance_may_change_the_chart_of_accounts(app: Application) -> laravel::Result<()> {
    let clerk = user_with("Accounts executive", None).await?;
    let finance = user_with("Head of Finance", None).await?;
    let account = json!({ "code": "5350", "name": "Training", "account_type": "expense" });

    app.post("/api/accounts")
        .acting_as(&clerk)
        .json(account.clone())
        .await
        .assert_forbidden();
    app.post("/api/accounts")
        .acting_as(&finance)
        .json(account)
        .await
        .assert_created()
        .assert_json(json!({ "code": "5350", "is_active": true }));

    let training = Account::by_code("5350").await?;
    app.patch(format!("/api/accounts/{}", training.id))
        .acting_as(&finance)
        .json(json!({ "is_active": false }))
        .await
        .assert_ok()
        .assert_json(json!({ "name": "Training", "is_active": false }));

    app.get("/api/accounts")
        .acting_as(&clerk)
        .await
        .assert_ok()
        .assert_json_fragment(json!({ "code": "1300" }));

    Ok(())
}

#[laravel::test]
async fn an_accounts_ledger_lists_its_lines(app: Application) -> laravel::Result<()> {
    let unit = software().await;
    let clerk = user_with("Accounts executive", Some(unit.id)).await?;
    let receivables = Account::by_code("1300").await?;
    ledger::post(
        Posting::new(unit.id, online().await.id, date(2027, 4, 2), "test", "Fee")
            .line(Line::debit(&receivables, 300))
            .line(Line::credit("billing.revenue.project", 300)),
    )
    .await?;

    app.get(format!(
        "/api/accounts/{}/ledger?business_unit_id={}&to=2027-04-30",
        receivables.id, unit.id
    ))
    .acting_as(&clerk)
    .await
    .assert_ok()
    .assert_json(
        json!({ "opening_balance_cents": 0, "lines": [{ "debit_cents": 300, "running_balance_cents": 300 }] }),
    );

    app.get(format!("/api/accounts/{}/ledger?to=2027-04-30", receivables.id))
        .acting_as(&clerk)
        .await
        .assert_forbidden();

    Ok(())
}
