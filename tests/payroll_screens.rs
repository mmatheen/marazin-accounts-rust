use app::models::payroll::{PayrollRun, Payslip, RunStatus};
use app::models::{BusinessUnit, Role, RoleAssignment, User};
use laravel::model::create;
use laravel::testing::prelude::*;

struct Setup {
    academy: BusinessUnit,
    officer: User,
    finance: User,
}

async fn setup() -> laravel::Result<Setup> {
    let academy = BusinessUnit::first_where(BusinessUnit::code.eq("MA")).await?.unwrap();
    let officer_role = Role::first_where(Role::name.eq("Payroll officer")).await?.unwrap();
    let finance_role = Role::first_where(Role::name.eq("Head of Finance")).await?.unwrap();
    let officer = User::factory().create().await?;
    let finance = User::factory().create().await?;
    create!(RoleAssignment {
        user_id: officer.id,
        role_id: officer_role.id,
        business_unit_id: academy.id
    })
    .await?;
    create!(RoleAssignment {
        user_id: finance.id,
        role_id: finance_role.id,
        business_unit_id: academy.id
    })
    .await?;
    Ok(Setup {
        academy,
        officer,
        finance,
    })
}

/// Adds a person with an employment and a basic salary through the screens' form routes.
async fn hire(app: &Application, s: &Setup) -> u64 {
    app.post("/payroll/employees")
        .acting_as(&s.officer)
        .form([
            ("employee_no", "1001"),
            ("full_name", "Amal Perera"),
            ("nic", "199012345678"),
            ("joined_on", "2026-01-01"),
            ("bank_name", "Bank of Ceylon"),
            ("bank_code", "7010"),
            ("branch_code", "001"),
            ("account_number", "1001001"),
            ("email", "amal@example.com"),
            ("attendance_device_user_id", ""),
        ])
        .await
        .assert_redirect();
    let employee = app::models::payroll::Employee::query().first_or_fail().await.unwrap();

    app.post(format!("/payroll/employees/{}/employments", employee.id))
        .acting_as(&s.officer)
        .form([
            ("business_unit_id", s.academy.id.to_string().as_str()),
            ("designation", "Executive"),
            ("starts_on", "2026-01-01"),
        ])
        .await
        .assert_redirect();
    let employment = app::models::payroll::Employment::query().first_or_fail().await.unwrap();

    app.post(format!("/payroll/employments/{}/salary-revisions", employment.id))
        .acting_as(&s.officer)
        .json(json!({
            "effective_from": "2026-01-01",
            "lines": [{ "component": "BASIC", "amount": "100000" }],
            "reason": "Starting salary",
        }))
        .await
        .assert_redirect();
    employee.id
}

#[laravel::test]
async fn every_payroll_screen_renders(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let employee = hire(&app, &s).await;

    app.get("/payroll/employees")
        .acting_as(&s.officer)
        .await
        .assert_inertia()
        .component("Payroll/Employees/Index")
        .has_count("employees", 1)
        .has("units");
    app.get(format!("/payroll/employees/{employee}"))
        .acting_as(&s.officer)
        .await
        .assert_inertia()
        .component("Payroll/Employees/Show")
        .has_count("employments", 1)
        .has_count("employments.0.revisions", 1)
        .has("balances");
    app.get("/payroll/attendance")
        .acting_as(&s.officer)
        .await
        .assert_inertia()
        .component("Payroll/Attendance/Index")
        .has("unmatched");
    app.get("/payroll/settings")
        .acting_as(&s.officer)
        .await
        .assert_redirect_to("/payroll/settings/pay-rules");
    app.get("/payroll/settings/pay-rules")
        .acting_as(&s.officer)
        .await
        .assert_inertia()
        .component("Payroll/Settings/PayRules")
        .has_count("employees", 1)
        .has_count("employments", 1)
        .equals("policy.multi_unit_policy", "combined");
    app.get("/payroll/settings/statutory?period=2026-11&taxable_pay=250000")
        .acting_as(&s.officer)
        .await
        .assert_inertia()
        .component("Payroll/Settings/Statutory")
        .has_count("rate_sets", 1)
        .equals("check.monthly_apit", "8000");
    app.get("/payroll/leave")
        .acting_as(&s.officer)
        .await
        .assert_inertia()
        .component("Payroll/Leave/Index");
    app.get("/payroll/loans")
        .acting_as(&s.officer)
        .await
        .assert_inertia()
        .component("Payroll/Loans/Index");
    app.get("/payroll/runs")
        .acting_as(&s.officer)
        .await
        .assert_inertia()
        .component("Payroll/Runs/Index");
    app.get("/payroll/reports")
        .acting_as(&s.officer)
        .await
        .assert_inertia()
        .component("Payroll/Reports/Index");
    Ok(())
}

#[laravel::test]
async fn screens_need_payroll_access(app: Application) -> laravel::Result<()> {
    let stranger = User::factory().create().await?;
    app.get("/payroll/employees").await.assert_redirect();
    app.get("/payroll/employees")
        .acting_as(&stranger)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn a_run_goes_from_draft_to_locked_on_screen(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    hire(&app, &s).await;

    app.post("/payroll/runs")
        .acting_as(&s.officer)
        .form([
            ("business_unit_id", s.academy.id.to_string().as_str()),
            ("period", "2026-11"),
            ("kind", "regular"),
        ])
        .await
        .assert_redirect();
    let run = PayrollRun::query().first_or_fail().await?;

    for step in ["calculation", "submission"] {
        app.post(format!("/payroll/runs/{}/{step}", run.id))
            .acting_as(&s.officer)
            .await
            .assert_redirect();
    }
    let request = PayrollRun::find_or_fail(run.id).await?.approval_request_id.unwrap();
    app.post(format!("/api/approvals/{request}/approve"))
        .acting_as(&s.finance)
        .json(json!({}))
        .await
        .assert_ok();
    app.post(format!("/payroll/runs/{}/lock", run.id))
        .acting_as(&s.finance)
        .await
        .assert_redirect();
    assert_eq!(PayrollRun::find_or_fail(run.id).await?.status, RunStatus::Locked);

    app.get(format!("/payroll/runs/{}", run.id))
        .acting_as(&s.officer)
        .await
        .assert_inertia()
        .component("Payroll/Runs/Show")
        .equals("run.status", "locked")
        .has_count("run.payslips", 1);

    let payslip = Payslip::query().first_or_fail().await?;
    app.get(format!("/payroll/payslips/{}/pdf", payslip.id))
        .acting_as(&s.officer)
        .await
        .assert_ok();
    app.get(format!("/payroll/runs/{}/bank-file", run.id))
        .acting_as(&s.officer)
        .await
        .assert_ok();
    app.get(format!("/payroll/runs/{}/journal?format=csv", run.id))
        .acting_as(&s.officer)
        .await
        .assert_ok();
    app.get("/payroll/returns/epf?period=2026-11&format=csv")
        .acting_as(&s.officer)
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn calculating_with_open_exceptions_shows_the_reason(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let employee = hire(&app, &s).await;
    create!(app::models::payroll::AttendanceDay::factory() {
        employee_id: employee,
        status: app::models::payroll::DayStatus::Absent,
        exception: "absent",
        approval_status: app::models::payroll::ApprovalStatus::Pending,
    })
    .await?;

    app.post("/payroll/runs")
        .acting_as(&s.officer)
        .form([
            ("business_unit_id", s.academy.id.to_string().as_str()),
            ("period", "2026-11"),
        ])
        .await
        .assert_redirect();
    let run = PayrollRun::query().first_or_fail().await?;

    app.post(format!("/payroll/runs/{}/calculation", run.id))
        .acting_as(&s.officer)
        .from(&format!("/payroll/runs/{}", run.id))
        .await
        .assert_redirect_back_with_errors(&["run"]);
    Ok(())
}

#[laravel::test]
async fn admins_change_payroll_approvers_on_screen(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let super_admin = Role::first_where(Role::name.eq("Super admin")).await?.unwrap();
    create!(RoleAssignment {
        user_id: admin.id,
        role_id: super_admin.id,
    })
    .await?;
    let finance = Role::first_where(Role::name.eq("Head of Finance")).await?.unwrap();
    let ceo = Role::first_where(Role::name.eq("CEO")).await?.unwrap();

    app.get("/payroll/settings/approval-rules")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Payroll/Settings/ApprovalRules")
        .has_count("chains", 5)
        .equals("chains.0.roles", json!([finance.id]));

    app.put("/payroll/settings/approval-rules/payroll_run")
        .acting_as(&admin)
        .json(json!({ "roles": [finance.id, ceo.id] }))
        .await
        .assert_redirect();

    app.get("/payroll/settings/approval-rules")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("chains.0.roles", json!([finance.id, ceo.id]));
    Ok(())
}

#[laravel::test]
async fn shifts_and_pay_rules_are_changed_on_screen(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    hire(&app, &s).await;
    let employee = app::models::payroll::Employee::query().first_or_fail().await?;
    let employment = app::models::payroll::Employment::query().first_or_fail().await?;

    app.patch(format!("/payroll/settings/pay-rules/employees/{}", employee.id))
        .acting_as(&s.officer)
        .json(json!({ "shift_start": "09:00", "shift_end": "18:00", "grace_minutes": 10, "weekly_off_days": [] }))
        .await
        .assert_redirect();
    app.patch(format!("/payroll/settings/pay-rules/employments/{}", employment.id))
        .acting_as(&s.officer)
        .json(json!({ "ot_rule": "multiple_of_hourly", "ot_rate": "1.5" }))
        .await
        .assert_redirect();

    let employee = app::models::payroll::Employee::find_or_fail(employee.id).await?;
    assert_eq!(employee.grace_minutes, 10);
    assert!(employee.weekly_off_days.0.is_empty());
    let employment = app::models::payroll::Employment::find_or_fail(employment.id).await?;
    assert_eq!(employment.ot_rule, app::models::payroll::OtRule::MultipleOfHourly);
    Ok(())
}
