use app::actions::ledger::{self, Line, Posting};
use app::models::{Account, BusinessUnit, Location, Role, RoleAssignment, User};
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};

async fn unit(code: &str) -> u64 {
    BusinessUnit::first_where(BusinessUnit::code.eq(code))
        .await
        .unwrap()
        .expect("seeded unit")
        .id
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

async fn post(unit: u64, on: Date, source: &str, debit: &str, credit: &str, cents: i64) -> laravel::Result<()> {
    let online = Location::first_where(Location::name.eq("Online"))
        .await?
        .expect("seeded");
    ledger::post(
        Posting::new(unit, online.id, on, source, source)
            .line(Line::debit(debit, cents))
            .line(Line::credit(credit, cents)),
    )
    .await?;

    Ok(())
}

/// An invoice of 1,000.00, 600.00 collected into the bank and 250.00 of expenses paid.
async fn a_month_of_trading(unit: u64) -> laravel::Result<()> {
    post(
        unit,
        date(2027, 4, 2),
        "test_invoice",
        "billing.receivables",
        "billing.revenue.project",
        100_000,
    )
    .await?;
    post(
        unit,
        date(2027, 4, 10),
        "test_receipt",
        "academy.bank",
        "billing.receivables",
        60_000,
    )
    .await?;
    post(
        unit,
        date(2027, 4, 20),
        "test_bill",
        "purchases.general_expense",
        "academy.bank",
        25_000,
    )
    .await?;
    Ok(())
}

fn amount(report: &serde_json::Value, label: &str) -> f64 {
    let row = report["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["cells"][0]["value"] == label)
        .unwrap_or_else(|| panic!("no row {label} in {report}"));
    let value = &row["cells"][1]["value"];
    value
        .as_str()
        .map_or_else(|| value.as_f64().unwrap(), |text| text.parse().unwrap())
}

#[laravel::test]
async fn statements_agree_with_the_ledger(app: Application) -> laravel::Result<()> {
    let software = unit("SW").await;
    a_month_of_trading(software).await?;
    let finance = user_with("Head of Finance", None).await?;
    let query = format!("business_unit_id={software}&from=2027-04-01&to=2027-04-30&format=json");

    let pnl = app
        .get(format!("/api/financial-reports/profit-and-loss?{query}"))
        .acting_as(&finance)
        .await
        .assert_ok()
        .json();
    assert_eq!(amount(&pnl, "Net profit"), 750.0);

    let sheet = app
        .get(format!("/api/financial-reports/balance-sheet?{query}"))
        .acting_as(&finance)
        .await
        .assert_ok()
        .json();
    assert_eq!(amount(&sheet, "Total assets"), 750.0);
    assert_eq!(amount(&sheet, "Total liabilities and equity"), 750.0);
    assert_eq!(amount(&sheet, "Profit for the year to date"), 750.0);

    let cash = app
        .get(format!("/api/financial-reports/cash-flow?{query}"))
        .acting_as(&finance)
        .await
        .assert_ok()
        .json();
    assert_eq!(amount(&cash, "Cash and bank at the start"), 0.0);
    assert_eq!(amount(&cash, "Cash and bank at the end"), 350.0);

    let trial = app
        .get(format!("/api/financial-reports/trial-balance?{query}"))
        .acting_as(&finance)
        .await
        .assert_ok()
        .json();
    let total = trial["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["cells"][1]["value"] == "Total")
        .expect("total row");
    let (debit, credit) = (&total["cells"][2]["value"], &total["cells"][3]["value"]);
    assert_eq!(debit.as_str().unwrap().parse::<f64>().unwrap(), 1_000.0);
    assert_eq!(debit, credit);

    Ok(())
}

#[laravel::test]
async fn reports_download_as_pdf_and_excel(app: Application) -> laravel::Result<()> {
    let software = unit("SW").await;
    a_month_of_trading(software).await?;
    let finance = user_with("Head of Finance", None).await?;
    let bank = Account::by_code("1200").await?;

    let response = app
        .get(format!(
            "/api/financial-reports/general-ledger?business_unit_id={software}&account_id={}&to=2027-04-30",
            bank.id
        ))
        .acting_as(&finance)
        .await;
    assert!(response.assert_ok().text().starts_with("%PDF"));

    app.get(format!(
        "/api/financial-reports/day-book?business_unit_id={software}&from=2027-04-01&to=2027-04-30&format=xlsx"
    ))
    .acting_as(&finance)
    .await
    .assert_ok();

    Ok(())
}

#[laravel::test]
async fn the_general_ledger_needs_an_account(app: Application) -> laravel::Result<()> {
    let finance = user_with("Head of Finance", None).await?;

    app.get("/api/financial-reports/general-ledger?format=json")
        .acting_as(&finance)
        .await
        .assert_unprocessable();

    Ok(())
}

#[laravel::test]
async fn consolidated_reports_need_a_company_wide_role(app: Application) -> laravel::Result<()> {
    let software = unit("SW").await;
    let accountant = user_with("Accounts executive", Some(software)).await?;

    app.get("/api/financial-reports/profit-and-loss?format=json")
        .acting_as(&accountant)
        .await
        .assert_forbidden();
    app.get(format!(
        "/api/financial-reports/profit-and-loss?business_unit_id={software}&format=json"
    ))
    .acting_as(&accountant)
    .await
    .assert_ok();

    Ok(())
}
