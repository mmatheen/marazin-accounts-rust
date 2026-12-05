use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("zoho_records", |table| {
            table.id();
            table.string("entity").length(60);
            table.string("zoho_id").length(60).nullable();
            table.integer("row_number");
            table.jsonb("payload");
            table.timestamps();

            table.index(["entity", "zoho_id"]);
        })
        .await?;

    tx.schema()
        .create("zoho_account_mappings", |table| {
            table.id();
            table.string("zoho_account_name").unique();
            table.string("zoho_account_type").nullable();
            table.string("account_code").length(20).nullable();
            table.foreign_id("business_unit_id").nullable().references("business_units").null_on_delete();
            table.timestamps();
        })
        .await
}
