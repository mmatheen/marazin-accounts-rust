use laravel::db::{AnyTransaction, Driver};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_logs", |table| {
            table.id();
            // No foreign keys: an audit row must outlive the records and users it describes.
            table.big_integer("user_id").nullable().index();
            table.big_integer("business_unit_id").nullable().index();
            table.string("action").length(50);
            table.string("auditable_type").length(100);
            table.big_integer("auditable_id").nullable();
            table.jsonb("before").nullable();
            table.jsonb("after").nullable();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.timestamp("created_at");

            table.index(["auditable_type", "auditable_id"]);
        })
        .await?;

    if tx.driver() == Driver::Postgres {
        tx.query(
            "CREATE FUNCTION audit_logs_are_append_only() RETURNS trigger AS $$
             BEGIN
                 RAISE EXCEPTION 'audit_logs rows cannot be changed or deleted';
             END;
             $$ LANGUAGE plpgsql",
        )
        .statement()
        .await?;

        tx.query(
            "CREATE TRIGGER audit_logs_append_only
             BEFORE UPDATE OR DELETE ON audit_logs
             FOR EACH ROW EXECUTE FUNCTION audit_logs_are_append_only()",
        )
        .statement()
        .await?;

        tx.query(
            "CREATE TRIGGER audit_logs_no_truncate
             BEFORE TRUNCATE ON audit_logs
             FOR EACH STATEMENT EXECUTE FUNCTION audit_logs_are_append_only()",
        )
        .statement()
        .await?;
    }

    Ok(())
}
