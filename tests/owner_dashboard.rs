use app::models::{BusinessUnit, Metric, PeriodActual, Role, RoleAssignment, ScopeType, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

#[laravel::test]
async fn owners_see_month_to_date_figures_for_their_units(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-11-20T10:00:00Z".parse::<laravel::time::Timestamp>().unwrap());
    let academy = BusinessUnit::first_where(BusinessUnit::code.eq("MA")).await?.unwrap();
    let software = BusinessUnit::first_where(BusinessUnit::code.eq("SW")).await?.unwrap();
    for (unit, amount) in [(&academy, 1_200_000), (&software, 300_000)] {
        create!(PeriodActual {
            business_unit_id: unit.id,
            scope_type: ScopeType::Unit,
            scope_id: unit.id,
            period: laravel::time::civil::date(2026, 11, 1),
            metric: Metric::Revenue,
            amount: Decimal::from(amount),
        })
        .await?;
    }

    let owner = User::factory().create().await?;
    let management = Role::first_where(Role::name.eq("Management")).await?.unwrap();
    create!(RoleAssignment {
        user_id: owner.id,
        role_id: management.id
    })
    .await?;

    let academy_accounts = User::factory().create().await?;
    let accounts = Role::first_where(Role::name.eq("Accounts executive")).await?.unwrap();
    create!(RoleAssignment {
        user_id: academy_accounts.id,
        role_id: accounts.id,
        business_unit_id: academy.id
    })
    .await?;

    app.get("/api/dashboard")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_json(json!({
            "as_of": "2026-11-20",
            "pending_approvals": 0,
            "units": [{ "code": "MA", "revenue": "1200000.00" }, { "code": "SW", "revenue": "300000.00" }],
        }));

    app.get("/api/dashboard")
        .acting_as(&academy_accounts)
        .await
        .assert_ok()
        .assert_json_count_at("units", 1)
        .assert_json_path("units.0.code", "MA");

    app.get("/api/dashboard").await.assert_unauthorized();

    Ok(())
}
