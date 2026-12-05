use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("employees", |table| {
            table.id();
            table.string("employee_no").unique();
            table.string("full_name");
            table.string("name_with_initials").nullable();
            table.string("nic").length(12).unique();
            table.string("epf_number").nullable();
            table.string("bank_name").nullable();
            table.string("bank_code").length(8).nullable();
            table.string("branch_code").length(8).nullable();
            table.string("account_number").length(32).nullable();
            table.string("email").nullable();
            table.string("whatsapp_number").length(20).nullable();
            table.string("payslip_channel").default("email");
            table.string("employee_type").default("permanent");
            table.date("joined_on");
            table.date("resigned_on").nullable();
            table.date("last_working_day").nullable();
            table.string("attendance_device_user_id").length(32).nullable().unique();
            table.time("shift_start").default("08:30:00");
            table.time("shift_end").default("17:00:00");
            table.integer("grace_minutes").default(10);
            table.integer("half_day_after_minutes").default(240);
            table.integer("ot_after_minutes").default(30);
            table.json("weekly_off_days").default("[7]");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("employments", |table| {
            table.id();
            table.foreign_id("employee_id").constrained().cascade_on_delete();
            table.foreign_id("business_unit_id").constrained();
            table.string("designation");
            table.string("department").nullable();
            table.string("location").nullable();
            table.date("starts_on");
            table.date("ends_on").nullable();
            table.string("no_pay_divisor").default("30");
            table.string("late_rule").default("none");
            table.decimal("late_rate", 12, 4).nullable();
            table.string("ot_rule").default("not_eligible");
            table.decimal("ot_rate", 12, 4).nullable();
            table.decimal("hours_per_day", 5, 2).default(8);
            table.timestamps();

            table.unique(["employee_id", "business_unit_id"]);
        })
        .await
}
