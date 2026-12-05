use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("salary_components", |table| {
            table.id();
            table.string("code").length(32).unique();
            table.string("name");
            table.string("kind");
            table.boolean("epf_etf_liable").default(false);
            table.boolean("apit_taxable").default(false);
            table.string("variability").default("fixed");
            table.boolean("prorated_by_attendance").default(false);
            table.boolean("in_rate_base").default(false);
            table.boolean("regular").default(true);
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("salary_revisions", |table| {
            table.id();
            table.foreign_id("employment_id").constrained().cascade_on_delete();
            table.date("effective_from");
            table.json("lines");
            table.text("reason");
            table.string("status").default("pending");
            table.big_integer("requested_by").nullable();
            table.big_integer("approval_request_id").nullable().index();
            table.timestamp("decided_at").nullable();
            table.text("rejection_reason").nullable();
            table.timestamps();

            table.index(["employment_id", "status", "effective_from"]);
        })
        .await?;

    // GUESS(input 9): starter flags follow the engine's starter catalogue and need the Head of Finance's yes or no...
    tx.query(
        "INSERT INTO salary_components
            (code, name, kind, epf_etf_liable, apit_taxable, variability, prorated_by_attendance, in_rate_base, regular, created_at, updated_at)
         VALUES
            ('BASIC', 'Basic salary', 'earning', true, true, 'fixed', true, true, true, now(), now()),
            ('ALLOW', 'Fixed allowance', 'earning', false, true, 'fixed', true, false, true, now(), now()),
            ('TRAVEL', 'Travelling allowance', 'earning', false, true, 'fixed', false, false, true, now(), now()),
            ('OT', 'Overtime', 'earning', false, true, 'variable', false, false, true, now(), now()),
            ('COMMISSION', 'Commission', 'earning', true, true, 'variable', false, false, true, now(), now()),
            ('INCENTIVE', 'Incentive', 'earning', false, true, 'variable', false, false, true, now(), now()),
            ('MENTOR', 'Staff mentor payout', 'earning', false, true, 'variable', false, false, true, now(), now()),
            ('ARREARS', 'Salary arrears', 'earning', true, true, 'variable', false, false, false, now(), now()),
            ('BONUS', 'Bonus', 'earning', false, true, 'variable', false, false, false, now(), now()),
            ('OTHER_DED', 'Other deduction', 'deduction', false, false, 'variable', false, false, true, now(), now())",
    )
    .statement()
    .await?;

    Ok(())
}
