use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("period_actuals", |table| {
            table.id();
            table.foreign_id("business_unit_id").constrained();
            table.string("scope_type").length(20);
            table.big_integer("scope_id");
            table.date("period");
            table.string("metric").length(40);
            table.decimal("amount", 18, 2);
            table.string("source").length(40).default("manual");
            table.timestamps();

            table.unique(["scope_type", "scope_id", "period", "metric"]);
        })
        .await
}
