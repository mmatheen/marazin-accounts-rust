// Amounts are written as rupees_cents, e.g. 120_000_00...
#![allow(clippy::inconsistent_digit_grouping)]

use app::actions::ledger::{self, Line, Posting};
use app::models::{
    Account, BankStatementLine, BusinessUnit, Location, MoneyAccount, Role, RoleAssignment, StatementLineStatus, User,
};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

struct Setup {
    unit: u64,
    other_unit: u64,
    location: u64,
    clerk: User,
    finance: User,
}

async fn assign(role: &str, unit: Option<u64>) -> laravel::Result<User> {
    let role = Role::first_where(Role::name.eq(role)).await?.unwrap();
    let user = User::factory().create().await?;
    create!(RoleAssignment {
        user_id: user.id,
        role_id: role.id,
        business_unit_id: unit
    })
    .await?;
    Ok(user)
}

async fn setup() -> laravel::Result<Setup> {
    let unit = BusinessUnit::first_where(BusinessUnit::code.eq("SW"))
        .await?
        .unwrap()
        .id;
    Ok(Setup {
        unit,
        other_unit: BusinessUnit::first_where(BusinessUnit::code.eq("MA"))
            .await?
            .unwrap()
            .id,
        location: Location::first_where(Location::name.eq("Online")).await?.unwrap().id,
        clerk: assign("Accounts executive", Some(unit)).await?,
        finance: assign("Head of Finance", None).await?,
    })
}

async fn open(app: &Application, s: &Setup, unit: u64, kind: &str, name: &str, float_cents: i64) -> u64 {
    app.post("/api/money-accounts")
        .acting_as(&s.finance)
        .json(json!({ "business_unit_id": unit, "kind": kind, "name": name, "float_cents": float_cents }))
        .await
        .assert_created()
        .json()["id"]
        .as_u64()
        .unwrap()
}

#[laravel::test]
async fn only_finance_opens_accounts_and_clerks_see_their_unit(app: Application) -> laravel::Result<()> {
    let s = setup().await?;

    app.post("/api/money-accounts")
        .acting_as(&s.clerk)
        .json(json!({ "business_unit_id": s.unit, "kind": "bank", "name": "Main" }))
        .await
        .assert_forbidden();

    open(&app, &s, s.unit, "bank", "Main", 0).await;
    open(&app, &s, s.other_unit, "bank", "Academy main", 0).await;

    let listed = app
        .get("/api/money-accounts")
        .acting_as(&s.clerk)
        .await
        .assert_ok()
        .json();
    assert_eq!(listed.as_array().unwrap().len(), 1);
    assert_eq!(listed[0]["name"], "Main");

    Ok(())
}

#[laravel::test]
async fn petty_cash_runs_through_the_api(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let disk = storage::fake("local")?;
    let bank = open(&app, &s, s.unit, "bank", "Main", 0).await;
    let petty = open(&app, &s, s.unit, "petty_cash", "Front desk box", 5_000_00).await;
    let bank_account = MoneyAccount::find_or_fail(bank).await?.account_id;
    ledger::post(
        Posting::new(s.unit, s.location, date(2027, 4, 1), "test_opening", "Opening")
            .line(Line::debit(bank_account, 50_000_00))
            .line(Line::credit("ledger.opening_balance_equity", 50_000_00)),
    )
    .await?;

    let top_up = app
        .post(format!("/api/money-accounts/{petty}/top-ups"))
        .acting_as(&s.clerk)
        .json(json!({ "from_money_account_id": bank, "location_id": s.location, "transferred_on": "2027-04-02" }))
        .await
        .assert_created()
        .json();
    assert_eq!(top_up["transfer"]["status"], "completed");
    assert_eq!(top_up["transfer"]["amount_cents"], 5_000_00);

    let general = Account::by_code("5900").await?.id;
    let voucher = app
        .post(format!("/api/money-accounts/{petty}/vouchers"))
        .acting_as(&s.clerk)
        .attach("receipt", Attachment::fake_image("bill.png", 100, 100))
        .form([
            ("location_id", s.location.to_string()),
            ("spent_on", "2027-04-03".to_string()),
            ("account_id", general.to_string()),
            ("description", "Courier".to_string()),
            ("amount_cents", "1200".to_string()),
        ])
        .await
        .assert_created()
        .json();
    disk.assert_exists(voucher["attachment_path"].as_str().unwrap()).await;

    app.post(format!("/api/money-accounts/{petty}/counts"))
        .acting_as(&s.clerk)
        .json(json!({ "location_id": s.location, "counted_on": "2027-04-04", "counted_cents": 4_988_00 }))
        .await
        .assert_created()
        .assert_json_path("difference_cents", 0);

    app.get(format!("/api/money-accounts/{petty}/balance?as_of=2027-04-30"))
        .acting_as(&s.clerk)
        .await
        .assert_ok()
        .assert_json_path("balance_cents", 4_988_00);

    Ok(())
}

#[laravel::test]
async fn a_statement_is_imported_matched_and_reconciled(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let bank = open(&app, &s, s.unit, "bank", "Main", 0).await;

    app.post("/api/bank-rules")
        .acting_as(&s.clerk)
        .json(json!({ "contains": "SMS ALERT", "direction": "money_out", "account_id": Account::by_code("5500").await?.id }))
        .await
        .assert_created();

    let csv = "Date,Description,Debit,Credit\n\
               01/04/2027,Cash deposit,,\"10,000.00\"\n\
               02/04/2027,SMS ALERT FEE,50.00,\n";
    let import = app
        .post(format!("/api/money-accounts/{bank}/statements"))
        .acting_as(&s.clerk)
        .attach("statement", Attachment::from_data(csv.as_bytes().to_vec(), "april.csv"))
        .await
        .assert_created()
        .json();
    assert_eq!(
        (import["line_count"].as_i64(), import["matched_count"].as_i64()),
        (Some(2), Some(1))
    );

    let deposit = BankStatementLine::first_where(BankStatementLine::status.eq(StatementLineStatus::Unmatched))
        .await?
        .unwrap();
    app.post(format!("/api/bank-statement-lines/{}/match", deposit.id))
        .acting_as(&s.clerk)
        .json(json!({ "account_id": Account::by_code("3300").await?.id, "memo": "Opening deposit" }))
        .await
        .assert_ok()
        .assert_json_path("status", "matched");

    app.post(format!("/api/money-accounts/{bank}/reconciliations"))
        .acting_as(&s.clerk)
        .json(json!({ "statement_date": "2027-04-30", "statement_balance_cents": 9_000_00 }))
        .await
        .assert_unprocessable();
    app.post(format!("/api/money-accounts/{bank}/reconciliations"))
        .acting_as(&s.clerk)
        .json(json!({ "statement_date": "2027-04-30", "statement_balance_cents": 9_950_00 }))
        .await
        .assert_created()
        .assert_json_path("summary.book_balance_cents", 9_950_00);

    app.post(format!("/api/money-accounts/{bank}/statements"))
        .acting_as(&s.clerk)
        .attach(
            "statement",
            Attachment::from_data(b"nothing useful".to_vec(), "april.csv"),
        )
        .await
        .assert_unprocessable();

    Ok(())
}

#[laravel::test]
async fn transfers_between_units_go_through_the_api(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let ours = open(&app, &s, s.unit, "bank", "Main", 0).await;
    let theirs = open(&app, &s, s.other_unit, "bank", "Academy", 0).await;

    app.post("/api/fund-transfers")
        .acting_as(&s.clerk)
        .json(json!({
            "from_money_account_id": theirs,
            "to_money_account_id": ours,
            "location_id": s.location,
            "transferred_on": "2027-04-10",
            "amount_cents": 1_000_00,
        }))
        .await
        .assert_forbidden();

    app.post("/api/fund-transfers")
        .acting_as(&s.clerk)
        .json(json!({
            "from_money_account_id": ours,
            "to_money_account_id": theirs,
            "location_id": s.location,
            "transferred_on": "2027-04-10",
            "amount_cents": 1_000_00,
        }))
        .await
        .assert_created()
        .assert_json_path("transfer.status", "completed");

    let listed = app
        .get("/api/fund-transfers")
        .acting_as(&s.clerk)
        .await
        .assert_ok()
        .json();
    assert_eq!(listed["data"].as_array().unwrap().len(), 1);

    Ok(())
}
