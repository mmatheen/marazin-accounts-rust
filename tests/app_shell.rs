use app::models::{BusinessUnit, Role, RoleAssignment, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn unit(code: &str) -> BusinessUnit {
    BusinessUnit::first_where(BusinessUnit::code.eq(code))
        .await
        .unwrap()
        .unwrap()
}

async fn user_with_role(role: &str, unit: Option<u64>) -> laravel::Result<User> {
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

#[laravel::test]
async fn a_one_unit_user_sees_only_their_unit_and_modules(app: Application) -> laravel::Result<()> {
    let academy = unit("MA").await;
    let officer = user_with_role("Payroll officer", Some(academy.id)).await?;

    app.get("/dashboard")
        .acting_as(&officer)
        .await
        .assert_inertia()
        .component("Dashboard")
        .has_count("units", 1)
        .equals("units.0.code", "MA")
        .equals("unit", academy.id)
        .equals("auth.roles", json!(["Payroll officer"]))
        .satisfies("permissions", |modules: Vec<String>| {
            modules.contains(&"payroll".to_owned()) && !modules.contains(&"users".to_owned())
        })
        .has_count("payroll", 1);

    Ok(())
}

#[laravel::test]
async fn a_company_wide_user_starts_in_the_company_view(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Super admin", None).await?;

    app.get("/dashboard")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("units", 2)
        .equals("unit", json!(null))
        .has_count("permissions", 15)
        .has_count("payroll", 2)
        .has_count("finance.units", 2);

    Ok(())
}

#[laravel::test]
async fn the_unit_switcher_scopes_the_app_to_one_unit(app: Application) -> laravel::Result<()> {
    let software = unit("SW").await;
    let admin = user_with_role("Super admin", None).await?;

    app.put("/selected-unit")
        .acting_as(&admin)
        .from("/dashboard")
        .json(json!({ "business_unit_id": software.id }))
        .await
        .assert_redirect_to("/dashboard")
        .assert_session_has("selected_unit", software.id);

    app.get("/dashboard")
        .acting_as(&admin)
        .with_session(json!({ "selected_unit": software.id }))
        .await
        .assert_inertia()
        .equals("unit", software.id)
        .has_count("payroll", 1)
        .equals("payroll.0.business_unit_id", software.id);

    app.put("/selected-unit")
        .acting_as(&admin)
        .json(json!({ "business_unit_id": null }))
        .await
        .assert_session_has("selected_unit", json!(null));

    Ok(())
}

#[laravel::test]
async fn nobody_can_switch_to_a_unit_they_cannot_see(app: Application) -> laravel::Result<()> {
    let academy = unit("MA").await;
    let software = unit("SW").await;
    let officer = user_with_role("Payroll officer", Some(academy.id)).await?;

    app.put("/selected-unit")
        .acting_as(&officer)
        .json(json!({ "business_unit_id": software.id }))
        .await
        .assert_forbidden();

    Ok(())
}
