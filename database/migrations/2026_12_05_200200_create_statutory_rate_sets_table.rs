use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("statutory_rate_sets", |table| {
            table.id();
            table.date("effective_from").unique();
            table.string("label");
            table.decimal("epf_employee", 6, 4);
            table.decimal("epf_employer", 6, 4);
            table.decimal("etf_employer", 6, 4);
            table.json("apit_bands");
            table.string("rounding").default("cents");
            table.timestamps();
        })
        .await?;

    // Rates from April 2025 (Y/A 2025/26, unchanged for 2026/27); the Head of Finance confirms them before the first live run...
    tx.query(
        r#"INSERT INTO statutory_rate_sets
            (effective_from, label, epf_employee, epf_employer, etf_employer, apit_bands, rounding, created_at, updated_at)
         VALUES
            ('2025-04-01', 'Sri Lanka from April 2025 (Y/A 2025/26, 2026/27)', 0.08, 0.12, 0.03,
             '[{"up_to":"1800000","rate":"0"},{"up_to":"2800000","rate":"0.06"},{"up_to":"3300000","rate":"0.18"},{"up_to":"3800000","rate":"0.24"},{"up_to":"4300000","rate":"0.30"},{"up_to":null,"rate":"0.36"}]',
             'cents', now(), now())"#,
    )
    .statement()
    .await?;

    Ok(())
}
