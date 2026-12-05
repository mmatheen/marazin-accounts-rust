use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("business_units", |table| {
            table.id();
            table.string("code").length(10).unique();
            table.string("name");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("locations", |table| {
            table.id();
            table.foreign_id("business_unit_id").nullable().constrained();
            table.string("name");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("api_tokens", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("token_hash").length(64).unique();
            table.timestamp("last_used_at").nullable();
            table.timestamp("expires_at").nullable();
            table.timestamps();
        })
        .await
}
