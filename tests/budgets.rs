use app::models::{BusinessUnit, Role, RoleAssignment, User};
use laravel::testing::prelude::*;

async fn unit(code: &str) -> laravel::Result<BusinessUnit> {
    Ok(BusinessUnit::first_where(BusinessUnit::code.eq(code))
        .await?
        .expect("seeded"))
}

async fn user_with_role(role: &str, unit: Option<u64>) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    let role = Role::first_where(Role::name.eq(role)).await?.expect("seeded");
    let mut assignment = RoleAssignment::create().user_id(user.id).role_id(role.id);
    if let Some(unit) = unit {
        assignment = assignment.business_unit_id(unit);
    }
    assignment.await?;

    Ok(user)
}

fn budget_json(unit: u64) -> serde_json::Value {
    json!({
        "name": "Academy 2026/27",
        "business_unit_id": unit,
        "scope_type": "unit",
        "scope_id": unit,
        "scope_name": "Marazin Academy",
        "starts_on": "2026-04-01",
        "lines": [
            { "period": "2026-11-01", "metric": "revenue", "amount": "1000000" },
            { "period": "2026-11-01", "metric": "expenses", "amount": "600000" },
            { "period": "2026-11-01", "metric": "leads", "amount": "120" },
            { "period": "2026-12-01", "metric": "revenue", "amount": "1100000" },
        ],
    })
}

#[laravel::test]
async fn budget_versus_actual_shows_the_variance(app: Application) -> laravel::Result<()> {
    let academy = unit("MA").await?;
    let finance = user_with_role("Head of Finance", None).await?;

    let budget_id = app
        .post("/api/budgets")
        .acting_as(&finance)
        .json(budget_json(academy.id))
        .await
        .assert_created()
        .json()["id"]
        .as_u64()
        .unwrap();

    app.put("/api/period-actuals")
        .acting_as(&finance)
        .json(json!({
            "business_unit_id": academy.id,
            "scope_type": "unit",
            "scope_id": academy.id,
            "period": "2026-11-20",
            "figures": [
                { "metric": "revenue", "amount": "1100000" },
                { "metric": "expenses", "amount": "650000" },
                { "metric": "leads", "amount": "100" },
            ],
        }))
        .await
        .assert_ok();

    app.get(format!("/api/budgets/{budget_id}"))
        .acting_as(&finance)
        .await
        .assert_ok()
        .assert_json(json!({
            "lines": [
                { "metric": "revenue", "variance": "100000.00", "variance_percent": "10.0", "favourable": true },
                { "metric": "expenses", "variance": "50000.00", "favourable": false },
                { "metric": "leads", "variance": "-20.00", "favourable": false },
                { "period": "2026-12-01", "metric": "revenue", "actual": null, "favourable": null },
            ],
        }));

    app.get(format!("/api/budgets/{budget_id}/export?format=xlsx"))
        .acting_as(&finance)
        .await
        .assert_ok()
        .assert_download(&format!("budget-vs-actual-{budget_id}.xlsx"));

    Ok(())
}

#[laravel::test]
async fn budgets_are_limited_to_the_units_a_user_works_in(app: Application) -> laravel::Result<()> {
    let academy = unit("MA").await?;
    let software = unit("SW").await?;
    let finance = user_with_role("Head of Finance", None).await?;
    let software_accounts = user_with_role("Accounts executive", Some(software.id)).await?;

    let budget_id = app
        .post("/api/budgets")
        .acting_as(&finance)
        .json(budget_json(academy.id))
        .await
        .assert_created()
        .json()["id"]
        .as_u64()
        .unwrap();

    app.get(format!("/api/budgets/{budget_id}"))
        .acting_as(&software_accounts)
        .await
        .assert_forbidden();
    app.get("/api/budgets")
        .acting_as(&software_accounts)
        .await
        .assert_ok()
        .assert_json_count_at("", 0);
    app.post("/api/budgets")
        .acting_as(&software_accounts)
        .json(budget_json(academy.id))
        .await
        .assert_forbidden();
    app.put("/api/period-actuals")
        .acting_as(&software_accounts)
        .json(json!({
            "business_unit_id": academy.id,
            "scope_type": "unit",
            "scope_id": academy.id,
            "period": "2026-11-01",
            "figures": [{ "metric": "revenue", "amount": "1" }],
        }))
        .await
        .assert_forbidden();

    Ok(())
}
