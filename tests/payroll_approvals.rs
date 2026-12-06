use app::models::payroll::{PayrollRun, RunStatus};
use app::models::{BusinessUnit, Role, RoleAssignment, User};
use laravel::model::create;
use laravel::testing::prelude::*;

struct Setup {
    officer: User,
    finance: User,
    coo: User,
    ceo: User,
    admin: User,
}

async fn role(name: &str) -> u64 {
    Role::first_where(Role::name.eq(name)).await.unwrap().unwrap().id
}

async fn user_with(role_name: &str) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    create!(RoleAssignment {
        user_id: user.id,
        role_id: role(role_name).await,
    })
    .await?;
    Ok(user)
}

async fn setup() -> laravel::Result<Setup> {
    Ok(Setup {
        officer: user_with("Payroll officer").await?,
        finance: user_with("Head of Finance").await?,
        coo: user_with("COO").await?,
        ceo: user_with("CEO").await?,
        admin: user_with("Super admin").await?,
    })
}

async fn unit(code: &str) -> u64 {
    BusinessUnit::first_where(BusinessUnit::code.eq(code))
        .await
        .unwrap()
        .unwrap()
        .id
}

/// An employee on `basic` in `unit`, and a calculated, submitted November run for that unit.
async fn submitted_run(app: &Application, s: &Setup, no: &str, unit: u64, basic: i64) -> u64 {
    let employee = app
        .post("/api/payroll/employees")
        .acting_as(&s.officer)
        .json(json!({
            "employee_no": no,
            "full_name": format!("Staff {no}"),
            "nic": format!("19900000{no}"),
            "epf_number": no,
            "bank_name": "Bank of Ceylon",
            "bank_code": "7010",
            "branch_code": "001",
            "account_number": format!("100{no}"),
            "joined_on": "2026-01-01",
        }))
        .await
        .assert_created()
        .json();
    let employment = app
        .post(format!("/api/payroll/employees/{}/employments", employee["id"]))
        .acting_as(&s.officer)
        .json(json!({ "business_unit_id": unit, "designation": "Executive", "starts_on": "2026-01-01" }))
        .await
        .assert_created()
        .json();
    app.post(format!(
        "/api/payroll/employments/{}/salary-revisions",
        employment["id"]
    ))
    .acting_as(&s.officer)
    .json(json!({
        "effective_from": "2026-01-01",
        "lines": [{ "component": "BASIC", "amount": basic.to_string() }],
        "reason": "Starting salary",
    }))
    .await
    .assert_created();

    let run = app
        .post("/api/payroll/payroll-runs")
        .acting_as(&s.officer)
        .json(json!({ "business_unit_id": unit, "period": "2026-11" }))
        .await
        .assert_created()
        .json();
    let run = run["id"].as_u64().unwrap();
    for step in ["calculation", "submission"] {
        app.post(format!("/api/payroll/payroll-runs/{run}/{step}"))
            .acting_as(&s.officer)
            .json(json!({}))
            .await
            .assert_ok();
    }
    run
}

async fn approve(app: &Application, approver: &User, run: u64) {
    let request = PayrollRun::find_or_fail(run)
        .await
        .unwrap()
        .approval_request_id
        .unwrap();
    app.post(format!("/api/approvals/{request}/approve"))
        .acting_as(approver)
        .json(json!({}))
        .await
        .assert_ok();
}

async fn status(run: u64) -> RunStatus {
    PayrollRun::find_or_fail(run).await.unwrap().status
}

#[laravel::test]
async fn by_default_the_head_of_finance_alone_approves_a_run(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let finance = role("Head of Finance").await;

    app.get("/api/payroll/approval-chains")
        .acting_as(&s.finance)
        .await
        .assert_ok()
        .assert_json_path("chains.0.transaction_type", "payroll_run")
        .assert_json_path("chains.0.roles", json!([finance]))
        .assert_json_path("chains.0.threshold", json!(null));

    let run = submitted_run(&app, &s, "1001", unit("MA").await, 100_000).await;
    assert_eq!(status(run).await, RunStatus::PendingApproval);
    approve(&app, &s.finance, run).await;
    assert_eq!(status(run).await, RunStatus::Approved);
    Ok(())
}

#[laravel::test]
async fn large_runs_go_to_the_coo_and_ceo_after_finance(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let (finance, coo, ceo) = (role("Head of Finance").await, role("COO").await, role("CEO").await);
    app.put("/api/payroll/approval-chains/payroll_run")
        .acting_as(&s.admin)
        .json(json!({ "roles": [finance], "threshold": "200000", "above_roles": [finance, coo, ceo] }))
        .await
        .assert_ok();

    let small = submitted_run(&app, &s, "1001", unit("MA").await, 100_000).await;
    approve(&app, &s.finance, small).await;
    assert_eq!(status(small).await, RunStatus::Approved);

    let large = submitted_run(&app, &s, "1002", unit("SW").await, 400_000).await;
    approve(&app, &s.finance, large).await;
    assert_eq!(status(large).await, RunStatus::PendingApproval);
    approve(&app, &s.coo, large).await;
    assert_eq!(status(large).await, RunStatus::PendingApproval);
    approve(&app, &s.ceo, large).await;
    assert_eq!(status(large).await, RunStatus::Approved);
    Ok(())
}

#[laravel::test]
async fn an_empty_chain_approves_runs_at_once(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    app.put("/api/payroll/approval-chains/payroll_run")
        .acting_as(&s.admin)
        .json(json!({ "roles": [] }))
        .await
        .assert_ok();

    let run = submitted_run(&app, &s, "1001", unit("MA").await, 100_000).await;
    assert_eq!(status(run).await, RunStatus::Approved);
    Ok(())
}

#[laravel::test]
async fn only_company_wide_approval_admins_change_chains(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let finance = role("Head of Finance").await;

    app.put("/api/payroll/approval-chains/payroll_run")
        .acting_as(&s.officer)
        .json(json!({ "roles": [] }))
        .await
        .assert_forbidden();
    app.put("/api/payroll/approval-chains/payroll_run")
        .acting_as(&s.admin)
        .json(json!({ "roles": [finance], "threshold": "200000" }))
        .await
        .assert_unprocessable();
    app.put("/api/payroll/approval-chains/payroll_run")
        .acting_as(&s.admin)
        .json(json!({ "roles": [999_999] }))
        .await
        .assert_unprocessable();
    app.put("/api/payroll/approval-chains/refund")
        .acting_as(&s.admin)
        .json(json!({ "roles": [] }))
        .await
        .assert_not_found();
    Ok(())
}
