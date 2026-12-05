use app::events::OnlinePaymentReceived;
use app::support::payhere::upper_md5;
use laravel::event;
use laravel::testing::prelude::*;

fn app_with_payhere() -> Application {
    app::testing::configure()
        .with_envs([
            ("PAYHERE_MERCHANT_ID", "1211149"),
            ("PAYHERE_MERCHANT_SECRET", "secret"),
        ])
        .create()
}

fn notification(status_code: &str, amount: &str) -> Vec<(&'static str, String)> {
    let sig = upper_md5(&format!("1211149INV-77{amount}LKR{status_code}{}", upper_md5("secret")));
    vec![
        ("merchant_id", "1211149".into()),
        ("order_id", "INV-77".into()),
        ("payment_id", "320025071278".into()),
        ("payhere_amount", amount.into()),
        ("payhere_currency", "LKR".into()),
        ("status_code", status_code.into()),
        ("md5sig", sig),
        ("method", "VISA".into()),
    ]
}

#[laravel::test(app = app_with_payhere)]
async fn a_genuine_payment_is_stored_and_announced(app: Application) -> laravel::Result<()> {
    let events = event::fake();

    app.post("/api/payhere/notify")
        .form(notification("2", "15000.00"))
        .await
        .assert_ok();

    app.assert_database_has(
        "online_payments",
        json!({ "gateway": "payhere", "order_id": "INV-77", "status": "success", "method": "VISA" }),
    )
    .await;
    events.assert_dispatched::<OnlinePaymentReceived>();

    Ok(())
}

#[laravel::test(app = app_with_payhere)]
async fn a_tampered_amount_is_rejected(app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let mut tampered = notification("2", "15000.00");
    tampered[3].1 = "150.00".into();

    app.post("/api/payhere/notify")
        .form(tampered)
        .await
        .assert_bad_request();

    app.assert_database_count("online_payments", 0).await;
    events.assert_not_dispatched::<OnlinePaymentReceived>();

    Ok(())
}

#[laravel::test(app = app_with_payhere)]
async fn a_failed_payment_is_recorded_without_announcing_it(app: Application) -> laravel::Result<()> {
    let events = event::fake();

    app.post("/api/payhere/notify")
        .form(notification("-2", "15000.00"))
        .await
        .assert_ok();

    app.assert_database_has("online_payments", json!({ "order_id": "INV-77", "status": "failed" }))
        .await;
    events.assert_not_dispatched::<OnlinePaymentReceived>();

    Ok(())
}
