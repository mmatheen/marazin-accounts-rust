use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("payroll_runs", |table| {
            table.id();
            table.foreign_id("business_unit_id").constrained();
            table.date("period");
            table.string("kind").default("regular");
            table.foreign_id("employee_id").nullable().constrained();
            table.foreign_id("corrects_run_id").nullable().references("payroll_runs");
            table.date("attendance_from");
            table.date("attendance_to");
            table.date("pay_date");
            table.string("status").default("draft");
            table.big_integer("approval_request_id").nullable().index();
            table.text("notes").nullable();
            table.integer("headcount").default(0);
            table.decimal("gross_earnings", 14, 2).default(0);
            table.decimal("total_deductions", 14, 2).default(0);
            table.decimal("net_pay", 14, 2).default(0);
            table.decimal("epf_employee", 14, 2).default(0);
            table.decimal("epf_employer", 14, 2).default(0);
            table.decimal("etf", 14, 2).default(0);
            table.decimal("apit", 14, 2).default(0);
            table.decimal("employer_cost", 14, 2).default(0);
            table.big_integer("created_by").nullable();
            table.timestamp("calculated_at").nullable();
            table.timestamp("locked_at").nullable();
            table.timestamps();

            table.index(["business_unit_id", "period"]);
        })
        .await?;

    tx.query(
        "CREATE UNIQUE INDEX payroll_runs_one_regular_per_unit_month
            ON payroll_runs (business_unit_id, period) WHERE kind = 'regular'",
    )
    .statement()
    .await?;

    tx.schema()
        .create("payroll_run_inputs", |table| {
            table.id();
            table.foreign_id("payroll_run_id").constrained().cascade_on_delete();
            table.foreign_id("employee_id").constrained().cascade_on_delete();
            table.string("component_code").length(32);
            table.decimal("amount", 14, 2);
            table.text("note").nullable();
            table.timestamps();

            table.unique(["payroll_run_id", "employee_id", "component_code"]).name("payroll_run_inputs_unique");
        })
        .await?;

    tx.schema()
        .create("payslips", |table| {
            table.id();
            table.foreign_id("payroll_run_id").constrained().cascade_on_delete();
            table.foreign_id("employee_id").constrained();
            table.foreign_id("employment_id").constrained();
            table.foreign_id("business_unit_id").constrained();
            table.json("earnings");
            table.json("deductions");
            table.decimal("gross_earnings", 14, 2);
            table.decimal("no_pay_days", 6, 2);
            table.decimal("epf_base", 14, 2);
            table.decimal("apit_base", 14, 2);
            table.decimal("epf_employee", 14, 2);
            table.decimal("apit", 14, 2);
            table.decimal("epf_employer", 14, 2);
            table.decimal("etf", 14, 2);
            table.decimal("total_deductions", 14, 2);
            table.decimal("net_pay", 14, 2);
            table.decimal("employer_cost", 14, 2);
            table.json("loan_recoveries").default("[]");
            table.json("leave").default("[]");
            table.json("attendance");
            table.json("variance").default("[]");
            table.json("warnings").default("[]");
            table.string("delivery_status").default("not_sent");
            table.timestamp("delivered_at").nullable();
            table.timestamps();

            table.unique(["payroll_run_id", "employee_id"]);
        })
        .await?;

    tx.schema()
        .create("loan_recoveries", |table| {
            table.id();
            table.foreign_id("staff_loan_id").constrained().cascade_on_delete();
            table.foreign_id("payroll_run_id").constrained().cascade_on_delete();
            table.decimal("amount", 14, 2);
            table.decimal("closing_balance", 14, 2);
            table.timestamps();

            table.unique(["staff_loan_id", "payroll_run_id"]);
        })
        .await
}
