use app::models::{BusinessUnit, Role, RoleAssignment, RolePermission, User};
use laravel::model::create;
use laravel::testing::prelude::*;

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
async fn admins_see_users_roles_and_the_permission_matrix(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Super admin", None).await?;

    app.get("/users")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Users/Index")
        .has("users")
        .has("roles")
        .has_count("modules", 15)
        .has_count("actions", 7)
        .equals("can.edit_roles", true);

    Ok(())
}

#[laravel::test]
async fn people_without_the_users_permission_cannot_open_it(app: Application) -> laravel::Result<()> {
    let academy = BusinessUnit::first_where(BusinessUnit::code.eq("MA")).await?.unwrap();
    let officer = user_with_role("Payroll officer", Some(academy.id)).await?;

    app.get("/users").acting_as(&officer).await.assert_forbidden();
    app.get("/audit").acting_as(&officer).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn an_admin_adds_a_user_who_can_then_sign_in(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Super admin", None).await?;
    let academy = BusinessUnit::first_where(BusinessUnit::code.eq("MA")).await?.unwrap();
    let officer = Role::first_where(Role::name.eq("Payroll officer")).await?.unwrap();

    app.post("/users")
        .acting_as(&admin)
        .from("/users")
        .json(json!({
            "name": "Nimali Silva",
            "email": "Nimali@Example.com",
            "password": "secret-pass-1",
            "role_id": officer.id,
            "business_unit_id": academy.id,
        }))
        .await
        .assert_redirect_to("/users");

    let created = User::first_where(User::email.eq("nimali@example.com")).await?.unwrap();
    app.assert_database_has(
        "role_assignments",
        json!({ "user_id": created.id, "role_id": officer.id, "business_unit_id": academy.id }),
    )
    .await;
    app.assert_database_has(
        "audit_logs",
        json!({ "action": "user.created", "auditable_id": created.id }),
    )
    .await;

    app.post("/login")
        .form([("email", "nimali@example.com"), ("password", "secret-pass-1")])
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn roles_are_given_and_taken_away(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Super admin", None).await?;
    let person = User::factory().create().await?;
    let finance = Role::first_where(Role::name.eq("Head of Finance")).await?.unwrap();

    app.post(format!("/users/{}/role-assignments", person.id))
        .acting_as(&admin)
        .json(json!({ "role_id": finance.id, "business_unit_id": null }))
        .await
        .assert_redirect();
    let assignment = RoleAssignment::first_where(RoleAssignment::user_id.eq(person.id))
        .await?
        .unwrap();
    assert_eq!(assignment.business_unit_id, None);

    app.delete(format!("/role-assignments/{}", assignment.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.assert_database_missing("role_assignments", json!({ "id": assignment.id }))
        .await;

    let own = RoleAssignment::first_where(RoleAssignment::user_id.eq(admin.id))
        .await?
        .unwrap();
    app.delete(format!("/role-assignments/{}", own.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn the_matrix_replaces_a_roles_permissions(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Super admin", None).await?;

    app.post("/roles")
        .acting_as(&admin)
        .json(json!({ "name": "Read-only reviewer", "description": "Reads the books" }))
        .await
        .assert_redirect();
    let auditor = Role::first_where(Role::name.eq("Read-only reviewer")).await?.unwrap();

    app.put(format!("/roles/{}/permissions", auditor.id))
        .acting_as(&admin)
        .json(json!({ "permissions": [
            { "module": "ledger", "action": "view" },
            { "module": "audit_log", "action": "view" },
        ] }))
        .await
        .assert_redirect();
    let count = RolePermission::query()
        .filter(RolePermission::role_id.eq(auditor.id))
        .count()
        .await?;
    assert_eq!(count, 2);

    app.put(format!("/roles/{}/permissions", auditor.id))
        .acting_as(&admin)
        .json(json!({ "permissions": [{ "module": "reports", "action": "view" }] }))
        .await
        .assert_redirect();
    let modules: Vec<_> = RolePermission::query()
        .filter(RolePermission::role_id.eq(auditor.id))
        .get()
        .await?
        .into_iter()
        .map(|permission| permission.module)
        .collect();
    assert_eq!(modules, vec![app::models::Module::Reports]);

    let super_admin = Role::first_where(Role::name.eq("Super admin")).await?.unwrap();
    app.put(format!("/roles/{}/permissions", super_admin.id))
        .acting_as(&admin)
        .json(json!({ "permissions": [] }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn people_change_their_own_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/password")
        .acting_as(&user)
        .json(
            json!({ "current_password": "wrong", "password": "new-secret-9", "password_confirmation": "new-secret-9" }),
        )
        .await
        .assert_invalid(&["current_password"]);

    app.put("/password")
        .acting_as(&user)
        .json(json!({ "current_password": "password", "password": "new-secret-9", "password_confirmation": "new-secret-9" }))
        .await
        .assert_redirect();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-secret-9")])
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn the_audit_log_lists_entries_newest_first(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Super admin", None).await?;
    app.put("/password")
        .acting_as(&admin)
        .json(json!({ "current_password": "password", "password": "new-secret-9", "password_confirmation": "new-secret-9" }))
        .await
        .assert_redirect();

    app.get("/audit?action=user.password")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/AuditLog/Index")
        .equals("entries.data.0.action", "user.password_changed")
        .equals("entries.total", 1)
        .has("people");

    Ok(())
}
