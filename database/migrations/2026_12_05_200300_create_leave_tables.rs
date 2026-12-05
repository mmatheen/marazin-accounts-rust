use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("holidays", |table| {
            table.id();
            table.date("date").unique();
            table.string("name");
            table.string("kind");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("leave_types", |table| {
            table.id();
            table.string("code").length(32).unique();
            table.string("name");
            table.boolean("is_paid").default(true);
            table.decimal("default_days", 5, 1).default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("leave_entitlements", |table| {
            table.id();
            table.foreign_id("employee_id").constrained().cascade_on_delete();
            table.foreign_id("leave_type_id").constrained().cascade_on_delete();
            table.integer("year");
            table.decimal("days", 5, 1);
            table.timestamps();

            table.unique(["employee_id", "leave_type_id", "year"]);
        })
        .await?;

    tx.schema()
        .create("leave_requests", |table| {
            table.id();
            table.foreign_id("employee_id").constrained().cascade_on_delete();
            table.foreign_id("leave_type_id").constrained();
            table.date("starts_on");
            table.date("ends_on");
            table.decimal("days", 5, 1);
            table.text("reason");
            table.string("status").default("pending");
            table.big_integer("requested_by").nullable();
            table.big_integer("approval_request_id").nullable().index();
            table.timestamp("decided_at").nullable();
            table.text("rejection_reason").nullable();
            table.timestamps();

            table.index(["employee_id", "status", "starts_on"]);
        })
        .await?;

    // GUESS(input 10): leave types and entitlements until the leave policy arrives...
    tx.query(
        "INSERT INTO leave_types (code, name, is_paid, default_days, created_at, updated_at) VALUES
            ('ANNUAL', 'Annual leave', true, 14, now(), now()),
            ('CASUAL', 'Casual leave', true, 7, now(), now()),
            ('MEDICAL', 'Medical leave', true, 7, now(), now()),
            ('NOPAY', 'No-pay leave', false, 0, now(), now())",
    )
    .statement()
    .await?;

    Ok(())
}
