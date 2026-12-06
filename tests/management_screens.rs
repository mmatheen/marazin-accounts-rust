use app::actions::ledger::{self, Line, Posting};
use app::models::{BusinessUnit, Investor, InvestorAgreement, Location, Role, RoleAssignment, User};
use laravel::testing::prelude::*;
use laravel::time::civil::date;

async fn unit(code: &str) -> BusinessUnit {
    BusinessUnit::first_where(BusinessUnit::code.eq(code))
        .await
        .unwrap()
        .expect("seeded unit")
}

async fn user_with(role: &str, unit: Option<u64>) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    let role = Role::first_where(Role::name.eq(role)).await?.expect("seeded role");
    let mut assignment = RoleAssignment::create().user_id(user.id).role_id(role.id);
    if let Some(unit) = unit {
        assignment = assignment.business_unit_id(unit);
    }
    assignment.await?;
    Ok(user)
}

#[laravel::test]
async fn the_dashboard_reads_the_ledger_when_no_figures_are_entered(app: Application) -> laravel::Result<()> {
    app.travel_to("2027-04-20T10:00:00Z".parse::<laravel::time::Timestamp>().unwrap());
    let software = unit("SW").await;
    let online = Location::first_where(Location::name.eq("Online")).await?.unwrap();
    ledger::post(
        Posting::new(software.id, online.id, date(2027, 4, 2), "test_receipt", "Receipt")
            .line(Line::debit("academy.bank", 150_000))
            .line(Line::credit("billing.revenue.project", 150_000)),
    )
    .await?;
    let owner = user_with("Management", None).await?;

    app.get("/api/dashboard")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_json_path("bank_and_cash", "1500.00")
        .assert_json_path("units.1.revenue", "1500.00")
        .assert_json_path("units.1.net_profit", "1500.00");

    Ok(())
}

#[laravel::test]
async fn investors_are_added_and_paid_on_screen(app: Application) -> laravel::Result<()> {
    let academy = unit("MA").await;
    let finance = user_with("Head of Finance", None).await?;

    app.get("/investors")
        .acting_as(&finance)
        .await
        .assert_inertia()
        .component("Investors/Index")
        .has_count("investors", 0)
        .has_count("payouts", 0);

    app.post("/investors")
        .acting_as(&finance)
        .form([("name", "Nimal Silva"), ("email", ""), ("phone", "")])
        .await
        .assert_redirect();
    let investor = Investor::query().first_or_fail().await?;

    app.post(format!("/investors/{}/agreements", investor.id))
        .acting_as(&finance)
        .json(json!({
            "reference": "INV-001",
            "business_unit_id": academy.id,
            "scope_type": "unit",
            "scope_id": academy.id,
            "scope_name": "Marazin Academy",
            "amount": "1000000",
            "profit_share_percent": "20",
            "starts_on": "2026-11-01",
            "payout_frequency": "monthly",
            "profit_basis": "accrual",
            "minimum_payout": "none",
            "carries_losses_forward": true,
        }))
        .await
        .assert_redirect();
    let agreement = InvestorAgreement::query().first_or_fail().await?;

    app.put("/accounting/monthly-figures")
        .acting_as(&finance)
        .json(json!({
            "business_unit_id": academy.id,
            "scope_type": "unit",
            "scope_id": academy.id,
            "period": "2026-11-01",
            "figures": [{ "metric": "net_profit_accrual", "amount": "500000" }],
        }))
        .await
        .assert_redirect();

    app.post(format!("/investor-agreements/{}/statements", agreement.id))
        .acting_as(&finance)
        .json(json!({ "period": "2026-11-01" }))
        .await
        .assert_redirect();
    app.post(format!("/investor-agreements/{}/payouts", agreement.id))
        .acting_as(&finance)
        .json(json!({ "paid_on": "2026-12-05", "amount": "100000", "reference": "" }))
        .await
        .assert_redirect();

    app.get(format!("/investors/{}", investor.id))
        .acting_as(&finance)
        .await
        .assert_inertia()
        .component("Investors/Show")
        .has_count("agreements", 1);
    app.get(format!("/investor-agreements/{}", agreement.id))
        .acting_as(&finance)
        .await
        .assert_inertia()
        .component("Investors/Agreement")
        .has_count("detail.statements", 1)
        .has_count("detail.payouts", 1)
        .equals("detail.statements.0.payout_due", "100000.00")
        .equals("detail.payable_balance", "0.00");
    app.get("/accounting/monthly-figures")
        .acting_as(&finance)
        .await
        .assert_inertia()
        .component("Reports/MonthlyFigures")
        .has_count("actuals", 1);

    Ok(())
}

#[laravel::test]
async fn budgets_and_reports_render_with_downloads(app: Application) -> laravel::Result<()> {
    let academy = unit("MA").await;
    let finance = user_with("Head of Finance", None).await?;

    app.post("/accounting/budgets")
        .acting_as(&finance)
        .json(json!({
            "name": "Academy 2026/27",
            "business_unit_id": academy.id,
            "scope_type": "unit",
            "scope_id": academy.id,
            "scope_name": "Marazin Academy",
            "starts_on": "2026-04-01",
            "lines": [{ "period": "2026-11-01", "metric": "revenue", "amount": "1000000" }],
        }))
        .await
        .assert_redirect();
    let budget = app::models::Budget::query().first_or_fail().await?;

    app.get("/accounting/budgets")
        .acting_as(&finance)
        .await
        .assert_inertia()
        .component("Budgets/Index")
        .has_count("budgets", 1);
    app.get(format!("/accounting/budgets/{}", budget.id))
        .acting_as(&finance)
        .await
        .assert_inertia()
        .component("Budgets/Show")
        .has_count("budget.lines", 1);
    app.get(format!("/accounting/budgets/{}/export?format=xlsx", budget.id))
        .acting_as(&finance)
        .await
        .assert_ok();

    app.get("/accounting/reports")
        .acting_as(&finance)
        .await
        .assert_redirect();
    app.get(format!(
        "/accounting/reports/balance-sheet?business_unit_id={}&to=2027-03-31",
        academy.id
    ))
    .acting_as(&finance)
    .await
    .assert_inertia()
    .component("Reports/Show")
    .equals("tab", "balance-sheet")
    .equals("report.title", "Balance sheet")
    .has("accounts");
    app.get("/accounting/reports/budget-vs-actual")
        .acting_as(&finance)
        .await
        .assert_inertia()
        .component("Reports/Show")
        .has_count("budgets", 1)
        .has_count("budget.lines", 1);
    app.get("/accounting/reports/general-ledger")
        .acting_as(&finance)
        .await
        .assert_inertia()
        .equals("report", serde_json::Value::Null);
    let pdf = app
        .get(format!(
            "/accounting/reports/profit-and-loss/export?business_unit_id={}&format=pdf",
            academy.id
        ))
        .acting_as(&finance)
        .await;
    assert!(pdf.assert_ok().text().starts_with("%PDF"));

    Ok(())
}

#[laravel::test]
async fn screens_respect_unit_access(app: Application) -> laravel::Result<()> {
    let software = unit("SW").await;
    let accountant = user_with("Accounts executive", Some(software.id)).await?;

    app.get("/accounting/reports/profit-and-loss")
        .acting_as(&accountant)
        .await
        .assert_forbidden();
    app.get("/investors").await.assert_redirect();

    Ok(())
}
