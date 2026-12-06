use app::models::payroll::ApprovalStatus;
use app::models::payroll::{
    AttendanceDay, DayStatus, Employee, LeaveRequest, PayrollRun, Payslip, RunStatus, SalaryRevision, StaffLoan,
};
use app::models::{BusinessUnit, Role, RoleAssignment, User};
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

struct Setup {
    academy: BusinessUnit,
    software: BusinessUnit,
    officer: User,
    finance: User,
}

/// A payroll officer for both units, and a Head of Finance who locks runs.
async fn setup() -> laravel::Result<Setup> {
    let academy = BusinessUnit::first_where(BusinessUnit::code.eq("MA")).await?.unwrap();
    let software = BusinessUnit::first_where(BusinessUnit::code.eq("SW")).await?.unwrap();
    let officer_role = Role::first_where(Role::name.eq("Payroll officer")).await?.unwrap();
    let finance_role = Role::first_where(Role::name.eq("Head of Finance")).await?.unwrap();

    let officer = User::factory().create().await?;
    let finance = User::factory().create().await?;
    for unit in [&academy, &software] {
        create!(RoleAssignment {
            user_id: officer.id,
            role_id: officer_role.id,
            business_unit_id: unit.id
        })
        .await?;
        create!(RoleAssignment {
            user_id: finance.id,
            role_id: finance_role.id,
            business_unit_id: unit.id
        })
        .await?;
    }

    Ok(Setup {
        academy,
        software,
        officer,
        finance,
    })
}

/// Creates an employee through the API with an employment in `unit` and an approved basic salary.
async fn hire(app: &Application, s: &Setup, employee_no: &str, unit: u64, basic: i64) -> Employee {
    let employee = app
        .post("/api/payroll/employees")
        .acting_as(&s.officer)
        .json(json!({
            "employee_no": employee_no,
            "full_name": format!("Staff {employee_no}"),
            "nic": format!("19900000{employee_no}"),
            "epf_number": employee_no,
            "bank_name": "Bank of Ceylon",
            "bank_code": "7010",
            "branch_code": "001",
            "account_number": format!("100{employee_no}"),
            "email": format!("{employee_no}@example.com"),
            "joined_on": "2026-01-01",
            "attendance_device_user_id": employee_no,
        }))
        .await
        .assert_created()
        .json();
    let employee_id = employee["id"].as_u64().unwrap();
    employ(app, s, employee_id, unit, basic).await;
    Employee::find_or_fail(employee_id).await.unwrap()
}

async fn employ(app: &Application, s: &Setup, employee_id: u64, unit: u64, basic: i64) {
    let employment = app
        .post(format!("/api/payroll/employees/{employee_id}/employments"))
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
}

async fn create_run(app: &Application, s: &Setup, unit: u64, extra: serde_json::Value) -> u64 {
    let mut body = json!({ "business_unit_id": unit, "period": "2026-11" });
    body.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    let run = app
        .post("/api/payroll/payroll-runs")
        .acting_as(&s.officer)
        .json(body)
        .await
        .assert_created()
        .json();
    run["id"].as_u64().unwrap()
}

/// Calculate, submit, approve as Head of Finance (the default chain) and lock.
async fn run_through(app: &Application, s: &Setup, run: u64) {
    app.post(format!("/api/payroll/payroll-runs/{run}/calculation"))
        .acting_as(&s.officer)
        .json(json!({}))
        .await
        .assert_ok();
    app.post(format!("/api/payroll/payroll-runs/{run}/submission"))
        .acting_as(&s.officer)
        .json(json!({}))
        .await
        .assert_ok();
    approve_run(app, &s.finance, run).await;
    app.post(format!("/api/payroll/payroll-runs/{run}/lock"))
        .acting_as(&s.finance)
        .json(json!({}))
        .await
        .assert_ok();
}

async fn approve_run(app: &Application, approver: &User, run: u64) {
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

fn dec(value: i64) -> Decimal {
    Decimal::from(value)
}

#[laravel::test]
async fn salary_revisions_without_an_approval_rule_take_effect_at_once(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    hire(&app, &s, "1001", s.academy.id, 100_000).await;

    let revision = SalaryRevision::query().first_or_fail().await?;
    assert_eq!(revision.status, ApprovalStatus::Approved);
    assert!(revision.approval_request_id.is_some());
    Ok(())
}

#[laravel::test]
async fn only_payroll_staff_can_see_employees(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    hire(&app, &s, "1001", s.academy.id, 100_000).await;
    let stranger = User::factory().create().await?;

    app.get("/api/payroll/employees")
        .acting_as(&stranger)
        .header("accept", "application/json")
        .await
        .assert_forbidden();
    app.get("/api/payroll/employees")
        .acting_as(&s.officer)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_json_count(1);
    Ok(())
}

#[laravel::test]
async fn a_regular_run_pays_epf_and_produces_every_output(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let employee = hire(&app, &s, "1001", s.academy.id, 100_000).await;
    let run = create_run(&app, &s, s.academy.id, json!({})).await;
    run_through(&app, &s, run).await;

    let payroll_run = PayrollRun::find_or_fail(run).await?;
    assert_eq!(payroll_run.status, RunStatus::Locked);

    let payslip = Payslip::first_where(Payslip::employee_id.eq(employee.id))
        .await?
        .unwrap();
    assert_eq!(payslip.gross_earnings, dec(100_000));
    assert_eq!(payslip.epf_employee, dec(8_000));
    assert_eq!(payslip.epf_employer, dec(12_000));
    assert_eq!(payslip.etf, dec(3_000));
    assert_eq!(payslip.apit, dec(0));
    assert_eq!(payslip.net_pay, dec(92_000));

    let pdf = app
        .get(format!("/api/payroll/payslips/{}/pdf", payslip.id))
        .acting_as(&s.officer)
        .await;
    pdf.assert_ok();
    assert!(pdf.text().starts_with("%PDF"));

    let bank = app
        .get(format!("/api/payroll/payroll-runs/{run}/bank-file"))
        .acting_as(&s.officer)
        .await;
    bank.assert_ok();
    assert!(bank.text().contains("1001001"), "bank file: {}", bank.text());

    let journal = app
        .get(format!("/api/payroll/payroll-runs/{run}/journal"))
        .acting_as(&s.officer)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .json();
    let (mut debits, mut credits) = (0.0, 0.0);
    for line in journal.as_array().unwrap() {
        debits += line["debit"].as_str().unwrap_or("0").parse::<f64>().unwrap();
        credits += line["credit"].as_str().unwrap_or("0").parse::<f64>().unwrap();
    }
    assert!(debits > 0.0);
    assert_eq!(debits, credits, "journal: {journal}");

    let epf = app
        .get("/api/payroll/returns/epf?period=2026-11")
        .acting_as(&s.officer)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .json();
    assert_eq!(epf["rows"].as_array().unwrap().len(), 1, "epf: {epf}");

    app.get("/api/payroll/returns/epf?period=2026-11&format=csv")
        .acting_as(&s.officer)
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn a_payroll_officer_cannot_lock_a_run(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    hire(&app, &s, "1001", s.academy.id, 100_000).await;
    let run = create_run(&app, &s, s.academy.id, json!({})).await;
    app.post(format!("/api/payroll/payroll-runs/{run}/calculation"))
        .acting_as(&s.officer)
        .json(json!({}))
        .await
        .assert_ok();
    app.post(format!("/api/payroll/payroll-runs/{run}/submission"))
        .acting_as(&s.officer)
        .json(json!({}))
        .await
        .assert_ok();

    app.post(format!("/api/payroll/payroll-runs/{run}/lock"))
        .acting_as(&s.officer)
        .json(json!({}))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn unresolved_attendance_exceptions_block_calculation(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    hire(&app, &s, "1001", s.academy.id, 100_000).await;

    // A Monday with a single punch is a missed punch.
    let file = "1001\t2026-11-02 08:20:00\t1\t0\n";
    app.post("/api/payroll/attendance-imports")
        .acting_as(&s.officer)
        .header("accept", "application/json")
        .attach(
            "file",
            Attachment::from_data(file.as_bytes().to_vec(), "device_attlog.dat"),
        )
        .await
        .assert_created();

    let day = AttendanceDay::query().first_or_fail().await?;
    assert_eq!(day.approval_status, ApprovalStatus::Pending);

    let run = create_run(&app, &s, s.academy.id, json!({})).await;
    app.post(format!("/api/payroll/payroll-runs/{run}/calculation"))
        .acting_as(&s.officer)
        .json(json!({}))
        .await
        .assert_unprocessable();

    // Correcting the day sends it for approval; with no rule it is approved at once.
    app.patch(format!("/api/payroll/attendance-days/{}", day.id))
        .acting_as(&s.officer)
        .json(json!({ "status": "present", "first_in": "08:20:00", "last_out": "17:05:00", "reason": "Forgot to punch out" }))
        .await
        .assert_ok();
    let day = AttendanceDay::find_or_fail(day.id).await?;
    assert_eq!(day.status, DayStatus::Present);
    assert_eq!(day.approval_status, ApprovalStatus::Approved);

    app.post(format!("/api/payroll/payroll-runs/{run}/calculation"))
        .acting_as(&s.officer)
        .json(json!({}))
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn approved_leave_marks_attendance_and_uses_the_balance(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let employee = hire(&app, &s, "1001", s.academy.id, 100_000).await;
    let annual = app
        .get("/api/payroll/leave-types")
        .acting_as(&s.officer)
        .header("accept", "application/json")
        .await
        .json();
    let annual_id = annual
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["code"] == "ANNUAL")
        .unwrap()["id"]
        .as_u64()
        .unwrap();

    app.post("/api/payroll/leave-requests")
        .acting_as(&s.officer)
        .json(json!({
            "employee_id": employee.id,
            "leave_type_id": annual_id,
            "starts_on": "2026-11-03",
            "ends_on": "2026-11-04",
            "days": "2",
            "reason": "Family event",
        }))
        .await
        .assert_created();

    let request = LeaveRequest::query().first_or_fail().await?;
    assert_eq!(request.status, ApprovalStatus::Approved);

    // No punches on those days: building attendance marks them as leave rather than absent.
    app.post("/api/payroll/attendance-builds")
        .acting_as(&s.officer)
        .json(json!({ "from": "2026-11-03", "to": "2026-11-04", "employee_id": employee.id }))
        .await
        .assert_ok();
    let days = AttendanceDay::query()
        .filter(AttendanceDay::employee_id.eq(employee.id))
        .get()
        .await?;
    assert_eq!(days.len(), 2);
    assert!(days.iter().all(|d| d.status == DayStatus::Leave));

    let balance = app
        .get(format!(
            "/api/payroll/employees/{}/leave-balance?year=2026",
            employee.id
        ))
        .acting_as(&s.officer)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .json();
    let annual = balance
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["leave_type"] == "ANNUAL")
        .unwrap()
        .clone();
    assert_eq!(
        annual["taken"].as_str().unwrap().parse::<f64>().unwrap(),
        2.0,
        "balance: {balance}"
    );
    Ok(())
}

#[laravel::test]
async fn locking_a_run_recovers_loan_instalments(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let employee = hire(&app, &s, "1001", s.academy.id, 100_000).await;
    app.post("/api/payroll/staff-loans")
        .acting_as(&s.officer)
        .json(json!({
            "employee_id": employee.id,
            "business_unit_id": s.academy.id,
            "kind": "loan",
            "amount": "30000",
            "instalment": "10000",
            "recover_from": "2026-11-01",
            "reason": "Medical",
        }))
        .await
        .assert_created();

    let run = create_run(&app, &s, s.academy.id, json!({})).await;
    run_through(&app, &s, run).await;

    let loan = StaffLoan::query().first_or_fail().await?;
    assert_eq!(loan.balance, dec(20_000));
    let payslip = Payslip::first_where(Payslip::employee_id.eq(employee.id))
        .await?
        .unwrap();
    assert_eq!(payslip.net_pay, dec(82_000));
    Ok(())
}

#[laravel::test]
async fn loans_are_capped_by_basic_salary_instalments_and_one_at_a_time(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let employee = hire(&app, &s, "1001", s.academy.id, 100_000).await;
    let loan = |amount: &str, instalment: &str| {
        json!({
            "employee_id": employee.id,
            "business_unit_id": s.academy.id,
            "kind": "loan",
            "amount": amount,
            "instalment": instalment,
            "recover_from": "2026-11-01",
            "reason": "Medical",
        })
    };

    app.post("/api/payroll/staff-loans")
        .acting_as(&s.officer)
        .json(loan("300001", "30000"))
        .await
        .assert_unprocessable()
        .assert_invalid(&["amount"]);
    app.post("/api/payroll/staff-loans")
        .acting_as(&s.officer)
        .json(loan("130000", "10000"))
        .await
        .assert_unprocessable()
        .assert_invalid(&["instalment"]);
    app.post("/api/payroll/staff-loans")
        .acting_as(&s.officer)
        .json(loan("300000", "25000"))
        .await
        .assert_created();
    app.post("/api/payroll/staff-loans")
        .acting_as(&s.officer)
        .json(loan("10000", "10000"))
        .await
        .assert_unprocessable()
        .assert_invalid(&["employee_id"]);
    Ok(())
}

#[laravel::test]
async fn a_final_settlement_pays_gratuity_after_five_years(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let long_serving = hire(&app, &s, "1001", s.academy.id, 100_000).await;
    let recent = hire(&app, &s, "1002", s.academy.id, 100_000).await;
    for (mut employee, joined_on) in [
        (long_serving.clone(), date(2020, 3, 1)),
        (recent.clone(), date(2022, 1, 1)),
    ] {
        update!(employee {
            joined_on,
            last_working_day: Some(date(2026, 11, 30)),
        })
        .await?;
    }

    for employee in [&long_serving, &recent] {
        let run = create_run(
            &app,
            &s,
            s.academy.id,
            json!({ "kind": "final_settlement", "employee_id": employee.id }),
        )
        .await;
        app.post(format!("/api/payroll/payroll-runs/{run}/calculation"))
            .acting_as(&s.officer)
            .json(json!({}))
            .await
            .assert_ok();
    }

    let gratuity = |payslip: &Payslip| {
        payslip
            .earnings
            .0
            .iter()
            .find(|line| line.code == "GRATUITY")
            .map(|line| line.amount.clone())
    };
    let six_years = Payslip::first_where(Payslip::employee_id.eq(long_serving.id))
        .await?
        .unwrap();
    assert_eq!(gratuity(&six_years), Some(dec(300_000)));
    assert_eq!(six_years.epf_base, dec(100_000));
    let four_years = Payslip::first_where(Payslip::employee_id.eq(recent.id)).await?.unwrap();
    assert_eq!(gratuity(&four_years), None);
    Ok(())
}

#[laravel::test]
async fn a_bonus_run_pays_only_the_bonus(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let employee = hire(&app, &s, "1001", s.academy.id, 100_000).await;
    let regular = create_run(&app, &s, s.academy.id, json!({})).await;
    run_through(&app, &s, regular).await;

    let bonus = create_run(&app, &s, s.academy.id, json!({ "kind": "bonus" })).await;
    app.post(format!("/api/payroll/payroll-runs/{bonus}/inputs"))
        .acting_as(&s.officer)
        .json(json!({ "employee_id": employee.id, "component_code": "BONUS", "amount": "50000" }))
        .await
        .assert_ok();
    run_through(&app, &s, bonus).await;

    let payslip = Payslip::query()
        .filter(Payslip::payroll_run_id.eq(bonus))
        .first_or_fail()
        .await?;
    assert_eq!(payslip.gross_earnings, dec(50_000));
    Ok(())
}

#[laravel::test]
async fn staff_in_both_units_get_one_payslip_from_each(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let employee = hire(&app, &s, "1001", s.academy.id, 100_000).await;
    employ(&app, &s, employee.id, s.software.id, 60_000).await;

    let academy_run = create_run(&app, &s, s.academy.id, json!({})).await;
    let software_run = create_run(&app, &s, s.software.id, json!({})).await;
    run_through(&app, &s, academy_run).await;
    run_through(&app, &s, software_run).await;

    let academy = Payslip::query()
        .filter(Payslip::payroll_run_id.eq(academy_run))
        .first_or_fail()
        .await?;
    let software = Payslip::query()
        .filter(Payslip::payroll_run_id.eq(software_run))
        .first_or_fail()
        .await?;
    assert_eq!(academy.gross_earnings, dec(100_000));
    assert_eq!(software.gross_earnings, dec(60_000));
    assert_eq!(academy.epf_employee, dec(8_000));
    assert_eq!(software.epf_employee, dec(4_800));
    // Combined pay of 160,000 is over the 150,000 relief, so APIT applies across the two units.
    assert!(academy.apit.clone() + software.apit.clone() > dec(0));
    Ok(())
}

/// An approved payroll-channel payout of `cents` for a staff mentor who is this employee.
async fn mentor_payout(employee_id: u64, through_on: &str, cents: i64) -> laravel::Result<i64> {
    use laravel::db;
    let employee = employee_id as i64;
    let suffix = format!("{employee}-{through_on}-{cents}");
    let empty = "{}";
    let course = db::query!(
        "INSERT INTO academy_courses (code, name, duration_months, fees, default_plan, created_at, updated_at)
         VALUES ({suffix}, 'Course', 6, CAST({empty} AS jsonb), CAST({empty} AS jsonb), now(), now()) RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .unwrap();
    let location = db::query!("SELECT id FROM locations ORDER BY id LIMIT 1")
        .scalar::<i64>()
        .await?
        .unwrap();
    let batch = db::query!(
        "INSERT INTO academy_batches (course_id, code, location_id, starts_on, ends_on, revenue_months, created_at, updated_at)
         VALUES ({course}, {suffix}, {location}, '2026-06-01', '2026-12-31', 6, now(), now()) RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .unwrap();
    let mentor = db::query!(
        "INSERT INTO academy_mentors (name, kind, employee_id, created_at, updated_at)
         VALUES ('Mentor', 'staff', {employee}, now(), now()) RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .unwrap();
    let assignment = db::query!(
        "INSERT INTO academy_mentor_assignments (batch_id, mentor_id, model, timing, created_at, updated_at)
         VALUES ({batch}, {mentor}, 'fixed', 'monthly', now(), now()) RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .unwrap();
    let through: laravel::time::civil::Date = through_on.parse().unwrap();
    Ok(db::query!(
        "INSERT INTO academy_mentor_payouts (mentor_assignment_id, through_on, channel, earned_to_date_cents,
           previously_paid_cents, gross_cents, refunds_deducted_cents, amount_cents, statement, approval_status,
           created_at, updated_at)
         VALUES ({assignment}, {through}, 'payroll', {cents}, 0, {cents}, 0, {cents}, CAST({empty} AS jsonb), 'approved', now(), now())
         RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .unwrap())
}

#[laravel::test]
async fn academy_mentor_payouts_are_paid_through_the_run(app: Application) -> laravel::Result<()> {
    use laravel::db;
    let s = setup().await?;
    let employee = hire(&app, &s, "1001", s.academy.id, 100_000).await;
    let due = mentor_payout(employee.id, "2026-11-30", 2_500_000).await?;
    let later = mentor_payout(employee.id, "2026-12-31", 700_000).await?;

    let run = create_run(&app, &s, s.academy.id, json!({})).await;
    run_through(&app, &s, run).await;

    let payslip = Payslip::first_where(Payslip::employee_id.eq(employee.id))
        .await?
        .unwrap();
    assert_eq!(payslip.gross_earnings, dec(125_000));
    assert!(payslip.earnings.0.iter().any(|line| line.code == "MENTOR"));

    let paid_on: Option<laravel::time::civil::Date> =
        db::query!("SELECT paid_on FROM academy_mentor_payouts WHERE id = {due}")
            .scalar()
            .await?;
    assert_eq!(paid_on, Some(PayrollRun::find_or_fail(run).await?.pay_date));
    let unpaid = db::query!("SELECT paid_on IS NULL FROM academy_mentor_payouts WHERE id = {later}")
        .scalar::<bool>()
        .await?;
    assert_eq!(unpaid, Some(true));
    Ok(())
}

#[laravel::test]
async fn late_days_can_be_accepted_as_recorded_in_one_go(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    hire(&app, &s, "1001", s.academy.id, 100_000).await;

    // Two Mondays, both an hour late.
    let file = "1001\t2026-11-02 09:00:00\t1\t0\n1001\t2026-11-02 17:30:00\t1\t0\n\
                1001\t2026-11-09 09:00:00\t1\t0\n1001\t2026-11-09 17:30:00\t1\t0\n";
    app.post("/api/payroll/attendance-imports")
        .acting_as(&s.officer)
        .header("accept", "application/json")
        .attach("file", Attachment::from_data(file.as_bytes().to_vec(), "attlog.dat"))
        .await
        .assert_created();
    let days = AttendanceDay::query()
        .filter(AttendanceDay::exception.eq("late"))
        .get()
        .await?;
    assert_eq!(days.len(), 2);
    let ids: Vec<u64> = days.iter().map(|d| d.id).collect();

    app.post("/api/payroll/attendance-confirmations")
        .acting_as(&s.officer)
        .json(json!({ "day_ids": ids, "reason": "Bus strike" }))
        .await
        .assert_ok()
        .assert_json_path("confirmed", 2);
    for id in &ids {
        let day = AttendanceDay::find_or_fail(*id).await?;
        assert_eq!(day.approval_status, ApprovalStatus::Approved);
        assert_eq!(day.late_minutes, days[0].late_minutes);
        assert_eq!(day.reason.as_deref(), Some("Bus strike"));
    }

    // Already handled, so they can't be accepted twice.
    app.post("/api/payroll/attendance-confirmations")
        .acting_as(&s.officer)
        .json(json!({ "day_ids": ids, "reason": "Again" }))
        .await
        .assert_invalid(&["day_ids"]);
    Ok(())
}

#[laravel::test]
async fn an_unmatched_fingerprint_id_can_be_linked_to_its_owner(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let mut employee = hire(&app, &s, "1001", s.academy.id, 100_000).await;
    update!(employee {
        attendance_device_user_id: None::<String>,
    })
    .await?;

    let file = "77\t2026-11-02 08:00:00\t1\t0\n77\t2026-11-02 17:00:00\t1\t0\n";
    app.post("/api/payroll/attendance-imports")
        .acting_as(&s.officer)
        .header("accept", "application/json")
        .attach("file", Attachment::from_data(file.as_bytes().to_vec(), "attlog.dat"))
        .await
        .assert_created();
    app.get("/api/payroll/unmatched-device-ids")
        .acting_as(&s.officer)
        .await
        .assert_ok()
        .assert_json_path("0.device_user_id", "77")
        .assert_json_path("0.punch_count", 2);

    app.post("/api/payroll/device-id-links")
        .acting_as(&s.officer)
        .json(json!({ "device_user_id": "77", "employee_id": employee.id }))
        .await
        .assert_ok();

    let employee = Employee::find_or_fail(employee.id).await?;
    assert_eq!(employee.attendance_device_user_id.as_deref(), Some("77"));
    let day = AttendanceDay::first_where(AttendanceDay::employee_id.eq(employee.id))
        .await?
        .unwrap();
    assert_eq!(day.status, DayStatus::Present);
    app.get("/api/payroll/unmatched-device-ids")
        .acting_as(&s.officer)
        .await
        .assert_json(json!([]));

    let other = hire(&app, &s, "1002", s.academy.id, 100_000).await;
    app.post("/api/payroll/device-id-links")
        .acting_as(&s.officer)
        .json(json!({ "device_user_id": "77", "employee_id": other.id }))
        .await
        .assert_invalid(&["employee_id"]);
    Ok(())
}

#[laravel::test]
async fn the_apit_checker_shows_deductions_band_by_band(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let check = app
        .get("/api/payroll/apit-check?period=2026-11&taxable_pay=250000")
        .acting_as(&s.officer)
        .await
        .assert_ok()
        .json();
    let amount = |key: &str| check[key].as_str().unwrap().parse::<f64>().unwrap();
    assert_eq!(amount("annual_taxable"), 3_000_000.0);
    assert_eq!(amount("annual_tax"), 96_000.0);
    assert_eq!(amount("monthly_apit"), 8_000.0);
    assert_eq!(amount("epf_employee"), 20_000.0);
    assert_eq!(amount("epf_employer"), 30_000.0);
    assert_eq!(amount("etf"), 7_500.0);
    assert_eq!(
        check["bands"][1]["tax"].as_str().unwrap().parse::<f64>().unwrap(),
        60_000.0
    );

    app.get("/api/payroll/apit-check?period=2026-11&taxable_pay=250000")
        .acting_as(&User::factory().create().await?)
        .await
        .assert_forbidden();
    Ok(())
}
