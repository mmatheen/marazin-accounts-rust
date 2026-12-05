use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("attendance_imports", |table| {
            table.id();
            table.string("file_name");
            table.string("format");
            table.integer("punch_count").default(0);
            table.integer("unmapped_count").default(0);
            table.json("unmapped_device_ids").default("[]");
            table.big_integer("imported_by").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("attendance_punches", |table| {
            table.id();
            table.foreign_id("attendance_import_id").constrained().cascade_on_delete();
            table.string("device_user_id").length(32);
            table.foreign_id("employee_id").nullable().constrained().null_on_delete();
            table.date_time("punched_at");
            table.timestamps();

            table.unique(["device_user_id", "punched_at"]);
            table.index(["employee_id", "punched_at"]);
        })
        .await?;

    tx.schema()
        .create("attendance_days", |table| {
            table.id();
            table.foreign_id("employee_id").constrained().cascade_on_delete();
            table.date("date");
            table.string("status");
            table.time("first_in").nullable();
            table.time("last_out").nullable();
            table.integer("late_minutes").default(0);
            table.integer("ot_minutes").default(0);
            table.string("exception").nullable();
            table.string("source").default("device");
            table.string("approval_status").default("approved");
            table.text("reason").nullable();
            table.big_integer("edited_by").nullable();
            table.big_integer("approval_request_id").nullable().index();
            table.timestamp("decided_at").nullable();
            table.text("rejection_reason").nullable();
            table.timestamps();

            table.unique(["employee_id", "date"]);
            table.index(["approval_status", "date"]);
        })
        .await
}
