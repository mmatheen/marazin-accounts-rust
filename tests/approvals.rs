use app::approvals::{self, NewApproval};
use app::events::{ApprovalAwaiting, ApprovalGranted, ApprovalRejected};
use app::models::{
    ApprovalRequest, ApprovalRule, ApprovalRuleLevel, ApprovalStatus, AuditLog, BusinessUnit, Role, RoleAssignment,
    TransactionType, User,
};
use laravel::event;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

struct Setup {
    academy: BusinessUnit,
    requester: User,
    finance: User,
    ceo: User,
}

/// A refund rule for the Academy: Head of Finance, then Management, for any amount.
async fn setup() -> laravel::Result<Setup> {
    let academy = BusinessUnit::first_where(BusinessUnit::code.eq("MA")).await?.unwrap();
    let finance_role = Role::first_where(Role::name.eq("Head of Finance")).await?.unwrap();
    let management = Role::first_where(Role::name.eq("Management")).await?.unwrap();

    let rule = create!(ApprovalRule {
        transaction_type: TransactionType::Refund,
        business_unit_id: academy.id,
        min_amount: Decimal::from(0),
        is_active: true,
    })
    .await?;

    for (level, role) in [(1, &finance_role), (2, &management)] {
        create!(ApprovalRuleLevel {
            approval_rule_id: rule.id,
            level,
            role_id: role.id
        })
        .await?;
    }

    let requester = User::factory().create().await?;
    let finance = User::factory().create().await?;
    let ceo = User::factory().create().await?;

    create!(RoleAssignment {
        user_id: finance.id,
        role_id: finance_role.id,
        business_unit_id: academy.id
    })
    .await?;
    create!(RoleAssignment {
        user_id: ceo.id,
        role_id: management.id
    })
    .await?;

    Ok(Setup {
        academy,
        requester,
        finance,
        ceo,
    })
}

fn refund(unit: u64, amount: i64) -> NewApproval {
    NewApproval {
        transaction_type: TransactionType::Refund,
        business_unit_id: unit,
        amount: Decimal::from(amount),
        subject_type: "refund".into(),
        subject_id: Some(7),
        summary: "Refund for student 7".into(),
        payload: serde_json::json!({ "student_id": 7 }),
    }
}

#[laravel::test]
async fn a_request_walks_every_level_before_it_is_granted(_app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let events = event::fake();

    let request = approvals::submit(&s.requester, refund(s.academy.id, 15_000)).await?;
    assert_eq!(request.status, ApprovalStatus::Pending);
    assert_eq!(request.total_levels, 2);

    assert_eq!(approvals::awaiting(&s.finance).await?.len(), 1);
    assert!(approvals::awaiting(&s.ceo).await?.is_empty());

    let request = approvals::approve(&s.finance, request.id).await?;
    assert_eq!((request.status, request.current_level), (ApprovalStatus::Pending, 2));
    events.assert_not_dispatched::<ApprovalGranted>();

    let request = approvals::approve(&s.ceo, request.id).await?;
    assert_eq!(request.status, ApprovalStatus::Approved);
    assert!(request.decided_at.is_some());

    events.assert_dispatched_times::<ApprovalAwaiting>(2);
    events.assert_dispatched_where::<ApprovalGranted>(|e| e.approval_request_id == request.id);

    let audited = AuditLog::query()
        .filter(AuditLog::auditable_id.eq(request.id))
        .count()
        .await?;
    assert_eq!(audited, 3);

    Ok(())
}

#[laravel::test]
async fn approvers_must_hold_the_current_levels_role(_app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let request = approvals::submit(&s.requester, refund(s.academy.id, 500)).await?;

    // Management is level 2, so it can't sign off level 1.
    assert!(approvals::approve(&s.ceo, request.id).await.is_err());
    assert!(approvals::approve(&s.requester, request.id).await.is_err());

    let request = ApprovalRequest::find_or_fail(request.id).await?;
    assert_eq!(request.current_level, 1);

    Ok(())
}

#[laravel::test]
async fn rejection_needs_a_reason_and_can_be_resubmitted(_app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let events = event::fake();
    let request = approvals::submit(&s.requester, refund(s.academy.id, 500)).await?;

    assert!(approvals::reject(&s.finance, request.id, "  ").await.is_err());

    let request = approvals::reject(&s.finance, request.id, "Wrong amount").await?;
    assert_eq!(request.status, ApprovalStatus::Rejected);
    events.assert_dispatched_where::<ApprovalRejected>(|e| e.reason == "Wrong amount");

    assert!(approvals::resubmit(&s.finance, request.id, None).await.is_err());

    let request = approvals::resubmit(&s.requester, request.id, Some(serde_json::json!({ "student_id": 8 }))).await?;
    assert_eq!((request.status, request.current_level), (ApprovalStatus::Pending, 1));
    assert_eq!(request.payload["student_id"], 8);

    Ok(())
}

#[laravel::test]
async fn transactions_no_rule_covers_are_approved_at_once(_app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let events = event::fake();
    let software = BusinessUnit::first_where(BusinessUnit::code.eq("SW")).await?.unwrap();

    let request = approvals::submit(&s.requester, refund(software.id, 500)).await?;

    assert_eq!(request.status, ApprovalStatus::Approved);
    events.assert_dispatched::<ApprovalGranted>();

    Ok(())
}

#[laravel::test]
async fn the_mobile_api_lists_and_approves_requests(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let request = approvals::submit(&s.requester, refund(s.academy.id, 500)).await?;

    app.get("/api/approvals")
        .json(serde_json::json!({}))
        .await
        .assert_unauthorized();

    app.get("/api/approvals")
        .acting_as(&s.finance)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_json_count(1);

    app.post(format!("/api/approvals/{}/reject", request.id))
        .acting_as(&s.finance)
        .json(serde_json::json!({}))
        .await
        .assert_unprocessable();

    app.post(format!("/api/approvals/{}/approve", request.id))
        .acting_as(&s.finance)
        .json(serde_json::json!({}))
        .await
        .assert_ok()
        .assert_json_path("current_level", 2);

    Ok(())
}
