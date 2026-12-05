// Amounts are written as rupees_cents, e.g. 120_000_00...
#![allow(clippy::inconsistent_digit_grouping)]

use app::models::{Account, BusinessUnit, Client, Invoice, InvoiceStatus, Location, Role, RoleAssignment, User};
use laravel::model::create;
use laravel::testing::prelude::*;

struct Setup {
    unit: u64,
    other_unit: u64,
    location: u64,
    clerk: User,
    bank: u64,
}

async fn setup() -> laravel::Result<Setup> {
    let unit = BusinessUnit::first_where(BusinessUnit::code.eq("SW"))
        .await?
        .unwrap()
        .id;
    let other_unit = BusinessUnit::first_where(BusinessUnit::code.eq("MA"))
        .await?
        .unwrap()
        .id;
    let location = Location::first_where(Location::name.eq("Online")).await?.unwrap().id;
    let role = Role::first_where(Role::name.eq("Accounts executive")).await?.unwrap();
    let clerk = User::factory().create().await?;
    create!(RoleAssignment {
        user_id: clerk.id,
        role_id: role.id,
        business_unit_id: unit
    })
    .await?;
    let bank = Account::by_code("1200").await?.id;

    Ok(Setup {
        unit,
        other_unit,
        location,
        clerk,
        bank,
    })
}

fn invoice_body(s: &Setup, client_id: u64) -> serde_json::Value {
    json!({
        "business_unit_id": s.unit,
        "location_id": s.location,
        "client_id": client_id,
        "invoice_type": "milestone",
        "issued_on": "2027-04-01",
        "lines": [{ "description": "Milestone 1", "quantity": "1", "unit_price_cents": 120_000_00 }],
    })
}

#[laravel::test]
async fn billing_needs_a_billing_role_in_the_unit(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    app.get("/api/invoices").json(json!({})).await.assert_unauthorized();

    let outsider = User::factory().create().await?;
    app.get("/api/clients").acting_as(&outsider).await.assert_forbidden();

    app.post("/api/clients")
        .acting_as(&s.clerk)
        .json(json!({ "business_unit_id": s.other_unit, "name": "Elsewhere" }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn an_invoice_is_drafted_issued_paid_and_shown_on_the_statement(app: Application) -> laravel::Result<()> {
    let s = setup().await?;

    app.post("/api/clients")
        .acting_as(&s.clerk)
        .json(json!({ "business_unit_id": s.unit, "name": "Billshop Ltd", "email": "accounts@billshop.test" }))
        .await
        .assert_created()
        .assert_json(json!({ "credit_days": 30 }));
    let client = Client::first_where(Client::name.eq("Billshop Ltd")).await?.unwrap();

    app.post("/api/invoices")
        .acting_as(&s.clerk)
        .json(invoice_body(&s, client.id))
        .await
        .assert_created()
        .assert_json(json!({ "status": "draft", "total_cents": 120_000_00, "due_on": "2027-05-01" }));
    let invoice = Invoice::query().first().await?.unwrap();

    app.post(format!("/api/invoices/{}/issue", invoice.id))
        .acting_as(&s.clerk)
        .await
        .assert_ok()
        .assert_json(json!({ "status": "issued", "number": "SW-INV-0001" }));

    app.patch(format!("/api/invoices/{}", invoice.id))
        .acting_as(&s.clerk)
        .json(json!({ "lines": [{ "description": "Changed", "quantity": "1", "unit_price_cents": 1 }] }))
        .await
        .assert_unprocessable();

    app.post("/api/client-payments")
        .acting_as(&s.clerk)
        .json(json!({
            "business_unit_id": s.unit,
            "location_id": s.location,
            "client_id": client.id,
            "account_id": s.bank,
            "received_on": "2027-04-10",
            "amount_cents": 50_000_00,
            "method": "bank_transfer",
            "allocations": [{ "invoice_id": invoice.id, "amount_cents": 50_000_00 }],
        }))
        .await
        .assert_created()
        .assert_json(json!({ "number": "SW-RCT-0001" }));

    assert_eq!(invoice.fresh().await?.unwrap().status, InvoiceStatus::PartiallyPaid);

    app.get(format!(
        "/api/clients/{}/statement?from=2027-04-01&to=2027-04-30",
        client.id
    ))
    .acting_as(&s.clerk)
    .await
    .assert_ok()
    .assert_json(json!({
        "opening_balance_cents": 0,
        "rows": [{ "kind": "invoice" }, { "kind": "payment", "balance_cents": 70_000_00 }],
        "closing_balance_cents": 70_000_00,
    }));

    Ok(())
}

#[laravel::test]
async fn invoices_refuse_clients_of_another_unit(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let foreign = create!(Client::factory() { business_unit_id: s.other_unit }).await?;

    app.post("/api/invoices")
        .acting_as(&s.clerk)
        .json(invoice_body(&s, foreign.id))
        .await
        .assert_invalid(&["client_id"]);

    app.post("/api/invoices")
        .acting_as(&s.clerk)
        .json(json!({ "business_unit_id": s.unit, "invoice_type": "nonsense", "lines": [] }))
        .await
        .assert_invalid(&["location_id", "client_id", "issued_on", "lines"]);

    Ok(())
}

#[laravel::test]
async fn quotations_are_approved_then_converted(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let client = create!(Client::factory() { business_unit_id: s.unit }).await?;

    let response = app
        .post("/api/quotations")
        .acting_as(&s.clerk)
        .json(json!({
            "business_unit_id": s.unit,
            "client_id": client.id,
            "issued_on": "2027-04-01",
            "project_name": "marketinghub.lk revamp",
            "lines": [{ "description": "Revamp", "quantity": "1", "unit_price_cents": 80_000_00 }],
        }))
        .await;
    response
        .assert_created()
        .assert_json(json!({ "number": "SW-QT-0001", "status": "draft" }));
    let id = response.json()["id"].as_u64().unwrap();

    app.post(format!("/api/quotations/{id}/submission"))
        .acting_as(&s.clerk)
        .await
        .assert_created()
        .assert_json(json!({ "transaction_type": "quotation", "status": "approved" }));

    app.post(format!("/api/quotations/{id}/conversion"))
        .acting_as(&s.clerk)
        .json(json!({ "location_id": s.location, "issued_on": "2027-04-03" }))
        .await
        .assert_created()
        .assert_json(json!({ "status": "draft", "invoice_type": "milestone", "total_cents": 80_000_00 }));

    app.get(format!("/api/quotations/{id}"))
        .acting_as(&s.clerk)
        .await
        .assert_json(json!({ "status": "converted" }));

    Ok(())
}

#[laravel::test]
async fn credit_notes_and_refunds_through_the_api(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let client = create!(Client::factory() { business_unit_id: s.unit }).await?;
    app.post("/api/invoices")
        .acting_as(&s.clerk)
        .json(invoice_body(&s, client.id))
        .await
        .assert_created();
    let invoice = Invoice::query().first().await?.unwrap();
    app.post(format!("/api/invoices/{}/issue", invoice.id))
        .acting_as(&s.clerk)
        .await
        .assert_ok();
    app.post("/api/client-payments")
        .acting_as(&s.clerk)
        .json(json!({
            "business_unit_id": s.unit,
            "location_id": s.location,
            "client_id": client.id,
            "account_id": s.bank,
            "received_on": "2027-04-10",
            "amount_cents": 120_000_00,
            "method": "cash",
            "allocations": [{ "invoice_id": invoice.id, "amount_cents": 120_000_00 }],
        }))
        .await
        .assert_created();

    app.post(format!("/api/invoices/{}/credit-notes", invoice.id))
        .acting_as(&s.clerk)
        .json(json!({ "amount_cents": 20_000_00, "issued_on": "2027-04-12", "reason": "Milestone reduced" }))
        .await
        .assert_created()
        .assert_json(json!({ "number": "SW-CN-0001" }));

    app.post(format!("/api/invoices/{}/refunds", invoice.id))
        .acting_as(&s.clerk)
        .json(json!({ "account_id": s.bank, "amount_cents": 20_000_00, "paid_on": "2027-04-13", "reason": "Return credit" }))
        .await
        .assert_created()
        .assert_json(json!({ "status": "paid" }));

    app.post(format!("/api/invoices/{}/void", invoice.id))
        .acting_as(&s.clerk)
        .json(json!({ "voided_on": "2027-04-14" }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn recurring_schedules_are_set_up_and_paused(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let client = create!(Client::factory() { business_unit_id: s.unit }).await?;

    let response = app
        .post("/api/recurring-invoices")
        .acting_as(&s.clerk)
        .json(json!({
            "business_unit_id": s.unit,
            "location_id": s.location,
            "client_id": client.id,
            "name": "SaaS subscription",
            "frequency": "monthly",
            "next_run_on": "2027-05-01",
            "auto_issue": true,
            "lines": [{ "description": "Billshop SaaS", "quantity": "1", "unit_price_cents": 9_900_00 }],
        }))
        .await;
    response
        .assert_created()
        .assert_json(json!({ "auto_issue": true, "is_active": true }));
    let id = response.json()["id"].as_u64().unwrap();

    app.patch(format!("/api/recurring-invoices/{id}"))
        .acting_as(&s.clerk)
        .json(json!({ "is_active": false }))
        .await
        .assert_ok()
        .assert_json(json!({ "is_active": false, "name": "SaaS subscription" }));

    Ok(())
}
