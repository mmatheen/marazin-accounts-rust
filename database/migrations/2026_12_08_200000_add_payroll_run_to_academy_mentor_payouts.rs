use laravel::db::AnyTransaction;

/// Staff-mentor payouts on the payroll channel are claimed by the payroll run that pays them.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("academy_mentor_payouts", |table| {
            table.foreign_id("payroll_run_id").nullable().references("payroll_runs").null_on_delete();
        })
        .await
}
