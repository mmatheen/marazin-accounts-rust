use laravel::db::{self, AnyTransaction};

// Draft chart for the Head of Finance to revise: codes, names and key mappings are placeholders...
const ACCOUNTS: &[(&str, &str, &str, bool)] = &[
    ("1100", "Cash on hand", "asset", false),
    ("1110", "Undeposited cash", "asset", false),
    ("1200", "Bank (unassigned)", "asset", false),
    ("1300", "Accounts receivable - clients", "asset", false),
    ("1310", "Accounts receivable - students", "asset", false),
    ("1350", "Due from other unit", "asset", true),
    ("1400", "Prepaid expenses", "asset", false),
    ("1450", "Staff loans and advances", "asset", false),
    ("1500", "Input VAT", "asset", false),
    ("2100", "Accounts payable", "liability", false),
    ("2200", "Deferred revenue - course fees", "liability", false),
    ("2210", "Customer advances", "liability", false),
    ("2300", "Fees held for awarding bodies", "liability", false),
    ("2310", "Student credit", "liability", false),
    ("2350", "Due to other unit", "liability", true),
    ("2400", "Salaries payable", "liability", false),
    ("2410", "EPF payable", "liability", false),
    ("2420", "ETF payable", "liability", false),
    ("2430", "APIT payable", "liability", false),
    ("2440", "Mentor payouts payable", "liability", false),
    ("2450", "Commission payable", "liability", false),
    ("2460", "Refunds payable", "liability", false),
    ("2500", "Output VAT and SSCL payable", "liability", false),
    ("2600", "Investor payouts payable", "liability", false),
    ("3100", "Share capital", "equity", false),
    ("3200", "Retained earnings", "equity", false),
    ("3300", "Opening balance equity", "equity", false),
    ("4100", "Course fee revenue", "income", false),
    ("4200", "Project revenue", "income", false),
    ("4210", "Licence revenue", "income", false),
    ("4220", "Recurring services revenue", "income", false),
    ("4230", "Reseller sales", "income", false),
    ("4300", "Marketing services revenue", "income", false),
    ("4900", "Other income", "income", false),
    ("4910", "Exchange gain", "income", false),
    ("4950", "Discounts allowed", "income", false),
    ("5100", "Salaries and wages", "expense", false),
    ("5110", "EPF employer contribution", "expense", false),
    ("5120", "ETF contribution", "expense", false),
    ("5200", "Mentor fees", "expense", false),
    ("5210", "Sales commission", "expense", false),
    ("5300", "Advertising", "expense", false),
    ("5310", "Hosting and software", "expense", false),
    ("5320", "Reseller cost of sales", "expense", false),
    ("5400", "Rent", "expense", false),
    ("5410", "Utilities", "expense", false),
    ("5500", "Bank charges", "expense", false),
    ("5510", "Exchange loss", "expense", false),
    ("5900", "General expenses", "expense", false),
];

const MAPPINGS: &[(&str, &str)] = &[
    ("academy.receivables", "1310"),
    ("academy.deferred_revenue", "2200"),
    ("academy.course_revenue", "4100"),
    ("academy.pass_through_liability", "2300"),
    ("academy.student_credit", "2310"),
    ("academy.cash_on_hand", "1100"),
    ("academy.undeposited_cash", "1110"),
    ("academy.bank", "1200"),
    ("academy.discounts", "4950"),
    ("academy.refunds_payable", "2460"),
    ("academy.mentor_payable", "2440"),
    ("academy.mentor_expense", "5200"),
    ("academy.commission_payable", "2450"),
    ("academy.commission_expense", "5210"),
    ("payroll.salaries_expense", "5100"),
    ("payroll.epf_employer_expense", "5110"),
    ("payroll.etf_expense", "5120"),
    ("payroll.mentor_expense", "5200"),
    ("payroll.salaries_payable", "2400"),
    ("payroll.epf_payable", "2410"),
    ("payroll.etf_payable", "2420"),
    ("payroll.apit_payable", "2430"),
    ("payroll.staff_loans", "1450"),
    ("billing.receivables", "1300"),
    ("billing.customer_advances", "2210"),
    ("billing.revenue.project", "4200"),
    ("billing.revenue.licence", "4210"),
    ("billing.revenue.retainer", "4200"),
    ("billing.revenue.reseller", "4230"),
    ("billing.revenue.recurring", "4220"),
    ("billing.revenue.marketing", "4300"),
    ("billing.discounts", "4950"),
    ("billing.refunds_payable", "2460"),
    ("purchases.payables", "2100"),
    ("purchases.general_expense", "5900"),
    ("purchases.input_tax", "1500"),
    ("tax.output", "2500"),
    ("banking.bank_charges", "5500"),
    ("ledger.due_from_unit", "1350"),
    ("ledger.due_to_unit", "2350"),
    ("ledger.opening_balance_equity", "3300"),
    ("ledger.retained_earnings", "3200"),
    ("ledger.exchange_gain", "4910"),
    ("ledger.exchange_loss", "5510"),
    ("investors.payouts_payable", "2600"),
];

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    for &(code, name, account_type, is_inter_unit) in ACCOUNTS {
        db::query!(
            tx,
            "INSERT INTO accounts (code, name, account_type, is_inter_unit, created_at, updated_at)
             VALUES ({code}, {name}, {account_type}, {is_inter_unit}, now(), now())"
        )
        .insert()
        .await?;
    }

    for &(key, code) in MAPPINGS {
        db::query!(
            tx,
            "INSERT INTO ledger_account_mappings (key, account_id, created_at, updated_at)
             SELECT {key}, id, now(), now() FROM accounts WHERE code = {code}"
        )
        .insert()
        .await?;
    }

    Ok(())
}
