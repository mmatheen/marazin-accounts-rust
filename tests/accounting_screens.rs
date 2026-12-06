// Amounts are written as rupees_cents, e.g. 120_000_00.
#![allow(clippy::inconsistent_digit_grouping)]

use app::models::{
    Account, Bill, BusinessUnit, Client, CostCentre, Invoice, Location, Project, Role, RoleAssignment, User, Vendor,
};
use laravel::model::create;
use laravel::testing::prelude::*;

struct Setup {
    unit: u64,
    location: u64,
    finance: User,
    bank: u64,
    rent: u64,
}

async fn setup() -> laravel::Result<Setup> {
    let unit = BusinessUnit::first_where(BusinessUnit::code.eq("SW"))
        .await?
        .unwrap()
        .id;
    let location = Location::first_where(Location::name.eq("Online")).await?.unwrap().id;
    let role = Role::first_where(Role::name.eq("Head of Finance")).await?.unwrap();
    let finance = User::factory().create().await?;
    create!(RoleAssignment {
        user_id: finance.id,
        role_id: role.id,
        business_unit_id: unit
    })
    .await?;

    Ok(Setup {
        unit,
        location,
        finance,
        bank: Account::by_code("1200").await?.id,
        rent: Account::by_code("5400").await?.id,
    })
}

/// Drafts and issues an invoice through the screens' routes.
async fn issued_invoice(app: &Application, s: &Setup, issued_on: &str, amount_cents: i64) -> Invoice {
    let client = match Client::first_where(Client::name.eq("Billshop Ltd")).await.unwrap() {
        Some(client) => client,
        None => {
            app.post("/sales/clients")
                .acting_as(&s.finance)
                .form([
                    ("business_unit_id", s.unit.to_string().as_str()),
                    ("name", "Billshop Ltd"),
                    ("email", "accounts@billshop.test"),
                ])
                .await
                .assert_redirect();
            Client::first_where(Client::name.eq("Billshop Ltd"))
                .await
                .unwrap()
                .unwrap()
        }
    };

    app.post("/sales/invoices")
        .acting_as(&s.finance)
        .json(json!({
            "business_unit_id": s.unit,
            "location_id": s.location,
            "client_id": client.id,
            "invoice_type": "milestone",
            "issued_on": issued_on,
            "lines": [{ "description": "Milestone", "quantity": "1", "unit_price_cents": amount_cents }],
        }))
        .await
        .assert_redirect();
    let invoice = Invoice::query()
        .order_by(Invoice::id.desc())
        .first_or_fail()
        .await
        .unwrap();

    app.post(format!("/sales/invoices/{}/issue", invoice.id))
        .acting_as(&s.finance)
        .await
        .assert_redirect();
    Invoice::find_or_fail(invoice.id).await.unwrap()
}

#[laravel::test]
async fn every_accounting_screen_renders(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let invoice = issued_invoice(&app, &s, "2027-04-01", 120_000_00).await;
    let client = invoice.client_id;
    let account = s.bank;

    for (path, component) in [
        ("/sales/invoices".to_string(), "Sales/Invoices/Index"),
        (format!("/sales/invoices/{}", invoice.id), "Sales/Invoices/Show"),
        ("/sales/payments".to_string(), "Sales/Payments/Index"),
        ("/sales/clients".to_string(), "Sales/Clients/Index"),
        (format!("/sales/clients/{client}"), "Sales/Clients/Show"),
        ("/sales/quotes".to_string(), "Sales/Quotations/Index"),
        ("/sales/recurring-invoices".to_string(), "Sales/Recurring/Index"),
        ("/sales/projects".to_string(), "Sales/Projects/Index"),
        ("/purchases/bills".to_string(), "Purchases/Bills/Index"),
        ("/purchases/expenses".to_string(), "Purchases/Expenses/Index"),
        ("/purchases/payments".to_string(), "Purchases/Payments/Index"),
        ("/purchases/vendors".to_string(), "Purchases/Vendors/Index"),
        ("/banking".to_string(), "Banking/Index"),
        ("/banking/rules".to_string(), "Banking/Rules/Index"),
        ("/accounting/journals".to_string(), "Accounting/Journals/Index"),
        (
            "/accounting/recurring-journals".to_string(),
            "Accounting/Journals/Recurring",
        ),
        ("/accounting/accounts".to_string(), "Accounting/Accounts/Index"),
        (format!("/accounting/accounts/{account}"), "Accounting/Accounts/Show"),
        ("/settings/accounting".to_string(), "Settings/Accounting"),
    ] {
        app.get(path)
            .acting_as(&s.finance)
            .await
            .assert_inertia()
            .component(component);
    }

    let journal = invoice.journal_entry_id.unwrap();
    app.get(format!("/accounting/journals/{journal}"))
        .acting_as(&s.finance)
        .await
        .assert_inertia()
        .component("Accounting/Journals/Show")
        .has_count("journal.lines", 2);
    Ok(())
}

#[laravel::test]
async fn screens_need_access(app: Application) -> laravel::Result<()> {
    let stranger = User::factory().create().await?;
    app.get("/sales/invoices").await.assert_redirect();
    for path in [
        "/sales/invoices",
        "/purchases/bills",
        "/banking",
        "/accounting/journals",
        "/settings/accounting",
    ] {
        app.get(path).acting_as(&stranger).await.assert_forbidden();
    }
    Ok(())
}

#[laravel::test]
async fn an_invoice_is_issued_and_paid_from_the_screens(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let invoice = issued_invoice(&app, &s, "2027-04-01", 50_000_00).await;
    assert_eq!(invoice.number.as_deref(), Some("SW-INV-0001"));

    app.post("/sales/payments")
        .acting_as(&s.finance)
        .json(json!({
            "business_unit_id": s.unit,
            "location_id": s.location,
            "client_id": invoice.client_id,
            "account_id": s.bank,
            "received_on": "2027-04-10",
            "amount_cents": 50_000_00,
            "method": "bank_transfer",
            "allocations": [{ "invoice_id": invoice.id, "amount_cents": 50_000_00 }],
        }))
        .await
        .assert_redirect();

    assert_eq!(Invoice::find_or_fail(invoice.id).await?.paid_cents, 50_000_00);
    Ok(())
}

#[laravel::test]
async fn aging_buckets_open_invoices_and_bills_by_days_overdue(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    // Due 30 days after issue (default credit days): 2027-05-01 and 2027-03-04.
    issued_invoice(&app, &s, "2027-04-01", 10_000_00).await;
    issued_invoice(&app, &s, "2027-02-02", 20_000_00).await;

    let aging = app
        .get("/api/receivables-aging?as_of=2027-04-15")
        .acting_as(&s.finance)
        .await
        .assert_ok()
        .json();
    assert_eq!(aging["rows"].as_array().unwrap().len(), 1);
    assert_eq!(aging["rows"][0]["name"], "Billshop Ltd");
    assert_eq!(aging["rows"][0]["documents"], 2);
    assert_eq!(aging["totals"]["current_cents"], 10_000_00);
    assert_eq!(aging["totals"]["days_31_60_cents"], 20_000_00);
    assert_eq!(aging["totals"]["total_cents"], 30_000_00);

    let vendor = create!(Vendor {
        name: "Landlord",
        credit_days: 0,
        currency: "LKR",
        ..
    })
    .await?;
    app.post("/purchases/bills")
        .acting_as(&s.finance)
        .json(json!({
            "business_unit_id": s.unit,
            "location_id": s.location,
            "vendor_id": vendor.id,
            "kind": "bill",
            "bill_date": "2027-01-01",
            "due_on": "2027-01-01",
            "lines": [{ "description": "Rent", "account_id": s.rent, "amount_cents": 80_000_00 }],
        }))
        .await
        .assert_redirect();
    let bill = Bill::query().first_or_fail().await?;
    app.post(format!("/purchases/bills/{}/submission", bill.id))
        .acting_as(&s.finance)
        .await
        .assert_redirect();

    let payables = app
        .get("/api/payables-aging?as_of=2027-04-15")
        .acting_as(&s.finance)
        .await
        .assert_ok()
        .json();
    assert_eq!(payables["rows"][0]["name"], "Landlord");
    assert_eq!(payables["totals"]["over_90_cents"], 80_000_00);
    Ok(())
}

#[laravel::test]
async fn expenses_are_listed_apart_from_bills(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    app.post("/purchases/bills")
        .acting_as(&s.finance)
        .json(json!({
            "business_unit_id": s.unit,
            "location_id": s.location,
            "kind": "expense",
            "paid_from_account_id": s.bank,
            "bill_date": "2027-04-05",
            "lines": [{ "description": "Tea", "account_id": s.rent, "amount_cents": 500_00 }],
        }))
        .await
        .assert_redirect();

    app.get("/purchases/expenses")
        .acting_as(&s.finance)
        .await
        .assert_inertia()
        .has_count("expenses.data", 1);
    app.get("/purchases/bills")
        .acting_as(&s.finance)
        .await
        .assert_inertia()
        .has_count("bills.data", 0);
    Ok(())
}

#[laravel::test]
async fn a_project_gets_its_own_cost_centre(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    app.post("/sales/projects")
        .acting_as(&s.finance)
        .form([
            ("business_unit_id", s.unit.to_string().as_str()),
            ("name", "Shop website"),
        ])
        .await
        .assert_redirect();

    let project = Project::first_where(Project::name.eq("Shop website")).await?.unwrap();
    let centre = CostCentre::find_or_fail(project.cost_centre_id.unwrap()).await?;
    assert_eq!(centre.kind, "project");
    assert_eq!(centre.name, "Shop website");

    app.get("/api/projects")
        .acting_as(&s.finance)
        .await
        .assert_ok()
        .assert_json(json!([{ "name": "Shop website" }]));
    Ok(())
}

#[laravel::test]
async fn a_manual_journal_is_saved_and_shown(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    app.post("/accounting/journals")
        .acting_as(&s.finance)
        .json(json!({
            "business_unit_id": s.unit,
            "location_id": s.location,
            "entry_date": "2027-04-05",
            "memo": "Accrue rent",
            "lines": [
                { "account_id": s.rent, "debit_cents": 1_000_00 },
                { "account_id": s.bank, "credit_cents": 1_000_00 },
            ],
        }))
        .await
        .assert_redirect();

    app.get("/accounting/journals")
        .acting_as(&s.finance)
        .await
        .assert_inertia()
        .has("journals");
    Ok(())
}
