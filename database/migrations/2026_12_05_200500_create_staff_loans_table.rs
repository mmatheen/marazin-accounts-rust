use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("staff_loans", |table| {
            table.id();
            table.foreign_id("employee_id").constrained().cascade_on_delete();
            table.foreign_id("business_unit_id").constrained();
            table.string("kind");
            table.decimal("amount", 14, 2);
            table.decimal("instalment", 14, 2);
            table.decimal("balance", 14, 2);
            table.date("recover_from");
            table.boolean("settle_in_full").default(false);
            table.text("reason");
            table.string("status").default("pending");
            table.date("paid_out_on").nullable();
            table.big_integer("requested_by").nullable();
            table.big_integer("approval_request_id").nullable().index();
            table.timestamp("decided_at").nullable();
            table.text("rejection_reason").nullable();
            table.timestamps();

            table.index(["employee_id", "status"]);
        })
        .await
}
