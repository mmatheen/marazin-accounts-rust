use app::models::{AuditLog, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_log_in_to_the_web_app(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    app.assert_database_has("audit_logs", json!({ "action": "auth.login", "user_id": user.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn wrong_passwords_are_refused(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "nope")])
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_mobile_app_signs_in_with_a_token(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/api/tokens")
        .json(json!({ "email": user.email, "password": "wrong", "device_name": "Pixel" }))
        .await
        .assert_unprocessable();

    let response = app
        .post("/api/tokens")
        .json(json!({ "email": user.email, "password": "password", "device_name": "Pixel" }))
        .await;
    response.assert_created();

    let token = response.json()["token"].as_str().unwrap().to_owned();

    app.get("/api/me")
        .token(&token)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_json_path("id", user.id);
    app.get("/api/me")
        .token("bogus")
        .header("accept", "application/json")
        .await
        .assert_unauthorized();

    let audited = AuditLog::query()
        .filter(AuditLog::action.eq("auth.token_issued"))
        .count()
        .await?;
    assert_eq!(audited, 1);

    Ok(())
}
