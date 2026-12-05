use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("online_payments", |table| {
            table.id();
            table.string("gateway").length(20);
            table.string("order_id").length(100);
            table.string("payment_id").length(100).nullable();
            table.decimal("amount", 18, 2);
            table.string("currency").length(3);
            table.string("status").length(20);
            table.string("method").length(30).nullable();
            table.jsonb("payload");
            table.timestamp("matched_at").nullable();
            table.timestamps();

            table.unique(["gateway", "order_id"]);
        })
        .await
}
