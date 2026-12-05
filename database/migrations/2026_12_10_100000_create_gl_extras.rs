use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tax_settings", |table| {
            table.id();
            table.foreign_id("business_unit_id").unique().constrained();
            table.boolean("vat_enabled").default(false);
            table.decimal("vat_rate", 6, 4).default("0.18");
            table.boolean("sscl_enabled").default(false);
            table.decimal("sscl_rate", 6, 4).default("0.025");
            table.string("vat_number").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .alter("invoices", |table| {
            table.big_integer("tax_cents").default(0);
        })
        .await?;

    tx.schema()
        .create("recurring_journals", |table| {
            table.id();
            table.foreign_id("business_unit_id").constrained();
            table.foreign_id("location_id").constrained();
            table.string("memo");
            table.enumeration("basis", ["both", "accrual", "cash"]);
            table.enumeration("frequency", ["monthly", "quarterly", "yearly"]);
            table.date("next_run_on");
            table.date("ends_on").nullable();
            table.jsonb("lines");
            table.enumeration("status", ["pending_approval", "active", "rejected", "paused", "ended"]);
            table.foreign_id("created_by_id").nullable().references("users");
            table.timestamps();
        })
        .await?;

    Ok(())
}
