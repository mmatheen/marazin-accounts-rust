use laravel::db::AnyTransaction;

/// Gratuity, paid in a leaver's final settlement (spec section 9, decision 6).
///
/// GUESS: not EPF/ETF liable (the Act pays it on leaving, not as wages) and kept out of the monthly APIT table, because
/// terminal benefits are taxed on their own schedule; the Head of Finance should confirm the tax treatment.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "INSERT INTO salary_components
            (code, name, kind, epf_etf_liable, apit_taxable, variability, prorated_by_attendance, in_rate_base, regular, created_at, updated_at)
         VALUES
            ('GRATUITY', 'Gratuity', 'earning', false, false, 'variable', false, false, false, now(), now())
         ON CONFLICT (code) DO NOTHING",
    )
    .statement()
    .await?;
    Ok(())
}
