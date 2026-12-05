use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("budgets", |table| {
            table.id();
            table.string("name");
            table.foreign_id("business_unit_id").constrained();
            table.string("scope_type").length(20);
            table.big_integer("scope_id");
            table.string("scope_name");
            table.date("starts_on");
            table.timestamps();

            table.index(["scope_type", "scope_id"]);
        })
        .await?;

    tx.schema()
        .create("budget_lines", |table| {
            table.id();
            table.foreign_id("budget_id").constrained().cascade_on_delete();
            table.date("period");
            table.string("metric").length(40);
            table.decimal("amount", 18, 2);
            table.timestamps();

            table.unique(["budget_id", "period", "metric"]);
        })
        .await
}
