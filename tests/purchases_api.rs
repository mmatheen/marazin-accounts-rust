// Amounts are written as rupees_cents, e.g. 120_000_00...
#![allow(clippy::inconsistent_digit_grouping)]

use app::models::{Account, Bill, BillStatus, BusinessUnit, Location, Role, RoleAssignment, User};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

struct Setup {
    unit: u64,
    other_unit: u64,
    location: u64,
    clerk: User,
    bank: u64,
    rent: u64,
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

    Ok(Setup {
        unit,
        other_unit,
        location,
        clerk,
        bank: Account::by_code("1200").await?.id,
        rent: Account::by_code("5400").await?.id,
    })
}

#[laravel::test]
async fn purchases_need_a_purchases_role(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    app.get("/api/bills").json(json!({})).await.assert_unauthorized();

    let outsider = User::factory().create().await?;
    app.get("/api/vendors").acting_as(&outsider).await.assert_forbidden();

    app.post("/api/bills")
        .acting_as(&s.clerk)
        .json(json!({
            "business_unit_id": s.other_unit,
            "location_id": s.location,
            "kind": "expense",
            "paid_from_account_id": s.bank,
            "bill_date": "2027-04-05",
            "lines": [{ "description": "Tea", "account_id": s.rent, "amount_cents": 500_00 }],
        }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn a_shared_bill_is_recorded_approved_and_paid(app: Application) -> laravel::Result<()> {
    let s = setup().await?;

    let vendor = app
        .post("/api/vendors")
        .acting_as(&s.clerk)
        .json(json!({ "name": "Landlord", "credit_days": 10 }))
        .await
        .assert_created()
        .json()["id"]
        .as_u64()
        .unwrap();

    let bill = app
        .post("/api/bills")
        .acting_as(&s.clerk)
        .json(json!({
            "business_unit_id": s.unit,
            "location_id": s.location,
            "vendor_id": vendor,
            "kind": "bill",
            "bill_date": "2027-04-01",
            "lines": [{
                "description": "April rent",
                "account_id": s.rent,
                "amount_cents": 200_000_00,
                "splits": [
                    { "business_unit_id": s.unit, "percent": "50" },
                    { "business_unit_id": s.other_unit, "percent": "50" },
                ],
            }],
        }))
        .await
        .assert_created()
        .json();
    assert_eq!(bill["due_on"], "2027-04-11");
    assert_eq!(bill["lines"].as_array().unwrap().len(), 2);
    let bill_id = bill["id"].as_u64().unwrap();

    app.post(format!("/api/bills/{bill_id}/submission"))
        .acting_as(&s.clerk)
        .await
        .assert_created();
    let posted = Bill::find_or_fail(bill_id).await?;
    assert_eq!(posted.status, BillStatus::Open);

    app.post("/api/vendor-payments")
        .acting_as(&s.clerk)
        .json(json!({
            "business_unit_id": s.unit,
            "location_id": s.location,
            "vendor_id": vendor,
            "account_id": s.bank,
            "paid_on": "2027-04-10",
            "amount_cents": 200_000_00,
            "method": "bank_transfer",
            "allocations": [{ "bill_id": bill_id, "amount_cents": 200_000_00 }],
        }))
        .await
        .assert_created();
    assert_eq!(Bill::find_or_fail(bill_id).await?.status, BillStatus::Paid);

    app.get(format!("/api/bills/{bill_id}"))
        .acting_as(&s.clerk)
        .await
        .assert_ok()
        .assert_json_path("vendor.name", "Landlord");

    Ok(())
}

#[laravel::test]
async fn expenses_take_a_receipt_before_approval(app: Application) -> laravel::Result<()> {
    let s = setup().await?;
    let disk = storage::fake("local")?;

    let bill_id = app
        .post("/api/bills")
        .acting_as(&s.clerk)
        .json(json!({
            "business_unit_id": s.unit,
            "location_id": s.location,
            "kind": "expense",
            "paid_from_account_id": s.bank,
            "bill_date": "2027-04-05",
            "currency": "USD",
            "exchange_rate": "300",
            "lines": [{ "description": "Domain", "account_id": s.rent, "foreign_amount_cents": 15_00 }],
        }))
        .await
        .assert_created()
        .json()["id"]
        .as_u64()
        .unwrap();
    assert_eq!(Bill::find_or_fail(bill_id).await?.total_cents, 4_500_00);

    app.post(format!("/api/bills/{bill_id}/submission"))
        .acting_as(&s.clerk)
        .await
        .assert_unprocessable();

    app.post(format!("/api/bills/{bill_id}/attachment"))
        .acting_as(&s.clerk)
        .attach("attachment", Attachment::fake_image("receipt.png", 200, 300))
        .await
        .assert_ok();
    let bill = Bill::find_or_fail(bill_id).await?;
    disk.assert_exists(bill.attachment_path.as_deref().unwrap()).await;

    app.post(format!("/api/bills/{bill_id}/submission"))
        .acting_as(&s.clerk)
        .await
        .assert_created();
    assert_eq!(Bill::find_or_fail(bill_id).await?.status, BillStatus::Paid);

    Ok(())
}

#[laravel::test]
async fn foreign_bills_need_an_exchange_rate(app: Application) -> laravel::Result<()> {
    let s = setup().await?;

    app.post("/api/bills")
        .acting_as(&s.clerk)
        .json(json!({
            "business_unit_id": s.unit,
            "location_id": s.location,
            "kind": "expense",
            "paid_from_account_id": s.bank,
            "bill_date": "2027-04-05",
            "currency": "USD",
            "lines": [{ "description": "Domain", "account_id": s.rent, "foreign_amount_cents": 15_00 }],
        }))
        .await
        .assert_invalid(&["exchange_rate"]);

    Ok(())
}
