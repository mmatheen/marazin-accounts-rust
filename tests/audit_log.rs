use app::audit::{self, Entry};
use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn audit_entries_keep_before_and_after_values(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let entry = audit::record(
        Some(&user),
        Entry::new("salary.changed", "employee", 4)
            .unit(1)
            .before(&json!({ "basic": 50000 }))
            .after(&json!({ "basic": 60000 })),
    )
    .await?;

    assert_eq!(entry.before.unwrap()["basic"], 50000);
    app.assert_database_has("audit_logs", json!({ "action": "salary.changed", "auditable_id": 4 }))
        .await;

    Ok(())
}

#[laravel::test]
async fn audit_entries_cannot_be_changed_or_deleted(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let entry = audit::record(Some(&user), Entry::new("test", "thing", 1)).await?;
    let id = entry.id;

    // Savepoints keep the test transaction usable after the trigger raises.
    let update = db::transaction(async |_| {
        db::query!("UPDATE audit_logs SET action = 'tampered' WHERE id = {id}")
            .update()
            .await
    })
    .await;
    assert!(update.is_err());

    let delete = db::transaction(async |_| db::query!("DELETE FROM audit_logs WHERE id = {id}").delete().await).await;
    assert!(delete.is_err());

    Ok(())
}
