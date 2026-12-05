use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("bank_file_templates", |table| {
            table.id();
            table.string("name").unique();
            table.string("file_extension").default("csv");
            table.text("header").nullable();
            table.text("row");
            table.text("footer").nullable();
            table.timestamps();
        })
        .await?;

    // GUESS(input 13): a generic CSV until each bank's sample bulk-transfer file arrives...
    tx.query(
        "INSERT INTO bank_file_templates (name, file_extension, header, row, footer, created_at, updated_at) VALUES
            ('Generic CSV', 'csv',
             'Beneficiary Name,Bank Code,Branch Code,Account Number,Amount,Reference,Value Date',
             '{name},{bank_code},{branch_code},{account_number},{amount},{reference},{pay_date}',
             NULL, now(), now())",
    )
    .statement()
    .await?;

    tx.schema()
        .create("payroll_journal_accounts", |table| {
            table.id();
            table.foreign_id("business_unit_id").nullable().constrained();
            table.string("purpose");
            table.string("account_name");
            table.timestamps();

            table.unique(["business_unit_id", "purpose"]);
        })
        .await?;

    // GUESS: Zoho Books account names for every unit (business_unit_id NULL) until the Head of Finance maps the new chart of accounts...
    tx.query(
        "INSERT INTO payroll_journal_accounts (business_unit_id, purpose, account_name, created_at, updated_at) VALUES
            (NULL, 'salaries_expense', 'Salaries and Employee Wages', now(), now()),
            (NULL, 'epf_expense', 'EPF Employer Contribution', now(), now()),
            (NULL, 'etf_expense', 'ETF Employer Contribution', now(), now()),
            (NULL, 'epf_payable', 'EPF Payable', now(), now()),
            (NULL, 'etf_payable', 'ETF Payable', now(), now()),
            (NULL, 'apit_payable', 'APIT Payable', now(), now()),
            (NULL, 'loans_receivable', 'Staff Loans Receivable', now(), now()),
            (NULL, 'advances_receivable', 'Salary Advances Receivable', now(), now()),
            (NULL, 'other_deductions_payable', 'Other Payroll Deductions Payable', now(), now()),
            (NULL, 'salaries_payable', 'Salaries Payable', now(), now())",
    )
    .statement()
    .await?;

    Ok(())
}
