use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // A rule matches a transaction type, optionally one unit, and an amount band.
    tx.schema()
        .create("approval_rules", |table| {
            table.id();
            table.string("transaction_type").length(50).index();
            table.foreign_id("business_unit_id").nullable().constrained();
            table.decimal("min_amount", 18, 2).default(0);
            table.decimal("max_amount", 18, 2).nullable();
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("approval_rule_levels", |table| {
            table.id();
            table.foreign_id("approval_rule_id").constrained().cascade_on_delete();
            table.integer("level");
            table.foreign_id("role_id").constrained();
            table.timestamps();

            table.unique(["approval_rule_id", "level"]);
        })
        .await?;

    tx.schema()
        .create("approval_requests", |table| {
            table.id();
            table.string("transaction_type").length(50);
            table.foreign_id("business_unit_id").constrained();
            table.decimal("amount", 18, 2);
            table.string("subject_type").length(100);
            table.big_integer("subject_id").nullable();
            table.string("summary");
            table.jsonb("payload").default("{}");
            table.foreign_id("approval_rule_id").nullable().constrained();
            table.integer("current_level").default(1);
            table.integer("total_levels").default(0);
            table.string("status").length(20).default("pending").index();
            table.foreign_id("requested_by").references("users");
            table.timestamp("decided_at").nullable();
            table.timestamps();

            table.index(["subject_type", "subject_id"]);
        })
        .await?;

    tx.schema()
        .create("approval_actions", |table| {
            table.id();
            table.foreign_id("approval_request_id").constrained().cascade_on_delete();
            table.integer("level");
            table.foreign_id("user_id").constrained();
            table.string("decision").length(20);
            table.text("reason").nullable();
            table.timestamps();
        })
        .await
}
