//! What a locked run releases (spec 4.6): payslip PDFs, the bank transfer file and the payroll journal export.

use std::collections::BTreeMap;

use laravel::numeric::Decimal;

use crate::config::payroll::Payroll;
use crate::models::BusinessUnit;
use crate::models::payroll::{
    BankFileTemplate, Employee, Employment, PayrollJournalAccount, PayrollRun, Payslip, PayslipLine, RunStatus,
};
use crate::support::payroll::bank_file::{self, Layout, Transfer};
use crate::support::payroll::csv::Csv;
use crate::support::payroll::money::{format, round2, zero};
use crate::support::payroll::pdf::{self, Align, Page};

/// Outputs are only released from a locked run.
pub fn ensure_locked(run: &PayrollRun) -> laravel::Result<()> {
    if run.status != RunStatus::Locked {
        return Err(laravel::abort_with(
            409,
            "Payslips, bank files, returns and journals are released only from a locked run.",
        ));
    }
    Ok(())
}

pub async fn payslip_pdf(payslip: &Payslip) -> laravel::Result<Vec<u8>> {
    let run = PayrollRun::find_or_fail(payslip.payroll_run_id).await?;
    let employee = Employee::find_or_fail(payslip.employee_id).await?;
    let employment = Employment::find_or_fail(payslip.employment_id).await?;
    let unit = BusinessUnit::find_or_fail(payslip.business_unit_id).await?;
    let company = Payroll::current().company_name;

    let mut page = Page::new();
    page.text(40.0, 50.0, 16.0, true, &company);
    page.text(40.0, 68.0, 10.0, false, &unit.name);
    page.text_aligned(555.0, 50.0, 14.0, true, "PAYSLIP", Align::Right);
    page.text_aligned(
        555.0,
        68.0,
        10.0,
        false,
        &format!("{} ({:?})", run.period.strftime("%B %Y"), run.kind),
        Align::Right,
    );
    page.rule(40.0, 80.0, 555.0);

    let details = [
        ("Employee", employee.full_name.clone()),
        ("Employee no", employee.employee_no.clone()),
        ("Designation", employment.designation.clone()),
        ("Department", employment.department.clone().unwrap_or_default()),
        ("NIC", employee.nic.clone()),
        ("EPF no", employee.epf_number.clone().unwrap_or_default()),
        ("Pay date", run.pay_date.to_string()),
        ("Bank account", masked(employee.account_number.as_deref())),
    ];
    for (index, (label, value)) in details.iter().enumerate() {
        let (x, y) = if index % 2 == 0 {
            (40.0, 100.0 + (index / 2) as f32 * 16.0)
        } else {
            (300.0, 100.0 + (index / 2) as f32 * 16.0)
        };
        page.text(x, y, 9.0, true, label);
        page.text(x + 80.0, y, 9.0, false, value);
    }

    let top = 180.0;
    page.text(40.0, top, 11.0, true, "Earnings");
    page.text(300.0, top, 11.0, true, "Deductions");
    page.rule(40.0, top + 6.0, 555.0);
    let rows = column(&mut page, 40.0, 280.0, top + 22.0, &payslip.earnings.0);
    let rows = rows.max(column(&mut page, 300.0, 555.0, top + 22.0, &payslip.deductions.0));
    let totals_y = top + 22.0 + rows as f32 * 15.0 + 6.0;
    page.rule(40.0, totals_y - 10.0, 555.0);
    page.text(40.0, totals_y + 4.0, 10.0, true, "Gross earnings");
    page.text_aligned(
        280.0,
        totals_y + 4.0,
        10.0,
        true,
        &format(&payslip.gross_earnings),
        Align::Right,
    );
    page.text(300.0, totals_y + 4.0, 10.0, true, "Total deductions");
    page.text_aligned(
        555.0,
        totals_y + 4.0,
        10.0,
        true,
        &format(&payslip.total_deductions),
        Align::Right,
    );

    let net_y = totals_y + 34.0;
    page.rule(40.0, net_y - 14.0, 555.0);
    page.text(40.0, net_y, 13.0, true, "Net pay (LKR)");
    page.text_aligned(555.0, net_y, 13.0, true, &format(&payslip.net_pay), Align::Right);
    page.rule(40.0, net_y + 8.0, 555.0);

    let employer_y = net_y + 32.0;
    page.text(40.0, employer_y, 10.0, true, "Employer contributions");
    page.text(40.0, employer_y + 16.0, 9.0, false, "EPF 12%");
    page.text_aligned(
        280.0,
        employer_y + 16.0,
        9.0,
        false,
        &format(&payslip.epf_employer),
        Align::Right,
    );
    page.text(40.0, employer_y + 30.0, 9.0, false, "ETF 3%");
    page.text_aligned(
        280.0,
        employer_y + 30.0,
        9.0,
        false,
        &format(&payslip.etf),
        Align::Right,
    );
    page.text(300.0, employer_y + 16.0, 9.0, false, "EPF earnings");
    page.text_aligned(
        555.0,
        employer_y + 16.0,
        9.0,
        false,
        &format(&payslip.epf_base),
        Align::Right,
    );
    page.text(300.0, employer_y + 30.0, 9.0, false, "No-pay days");
    page.text_aligned(
        555.0,
        employer_y + 30.0,
        9.0,
        false,
        &payslip.no_pay_days.normalized().to_string(),
        Align::Right,
    );

    let mut y = employer_y + 56.0;
    if !payslip.leave.0.is_empty() {
        page.text(40.0, y, 10.0, true, "Leave this month");
        for leave in &payslip.leave.0 {
            y += 14.0;
            page.text(
                40.0,
                y,
                9.0,
                false,
                &format!(
                    "{}: {} taken, {} unpaid, {} left",
                    leave.leave_type,
                    leave.taken.normalized(),
                    leave.unpaid.normalized(),
                    leave.closing_balance.normalized()
                ),
            );
        }
        y += 22.0;
    }
    for recovery in &payslip.loan_recoveries.0 {
        let kind = if recovery.is_advance { "Advance" } else { "Loan" };
        page.text(
            40.0,
            y,
            9.0,
            false,
            &format!(
                "{kind} {} balance after this payslip: LKR {}",
                recovery.staff_loan_id,
                format(&recovery.closing_balance)
            ),
        );
        y += 14.0;
    }

    page.text(
        40.0,
        800.0,
        8.0,
        false,
        &format!(
            "Computer-generated payslip, reference {}. No signature is required.",
            run.reference()
        ),
    );

    Ok(pdf::render(&[page]))
}

pub fn payslip_file_name(payslip: &Payslip, employee: &Employee, run: &PayrollRun) -> String {
    format!(
        "payslip-{}-{}-{}.pdf",
        employee.employee_no,
        run.period.strftime("%Y-%m"),
        payslip.id
    )
}

/// The bulk transfer file for a locked run in a bank's template. Payslips with no net pay or no bank account are
/// listed in `missing` instead.
pub async fn bank_file(run: &PayrollRun, template: &BankFileTemplate) -> laravel::Result<(String, Vec<String>)> {
    let payslips = Payslip::query()
        .filter(Payslip::payroll_run_id.eq(run.id))
        .order_by(Payslip::id.asc())
        .get()
        .await?;
    let mut transfers = Vec::new();
    let mut missing = Vec::new();

    for payslip in payslips.iter().filter(|p| p.net_pay > zero()) {
        let employee = Employee::find_or_fail(payslip.employee_id).await?;
        let (Some(account), Some(bank)) = (employee.account_number.clone(), employee.bank_code.clone()) else {
            missing.push(employee.full_name.clone());
            continue;
        };
        transfers.push(Transfer {
            name: employee.display_name().to_owned(),
            employee_no: employee.employee_no.clone(),
            account_number: account,
            bank_code: bank,
            branch_code: employee.branch_code.clone().unwrap_or_default(),
            amount_cents: cents(&payslip.net_pay),
        });
    }

    let layout = Layout {
        header: template.header.as_deref(),
        row: &template.row,
        footer: template.footer.as_deref(),
    };
    Ok((
        bank_file::render(&layout, &transfers, &run.reference(), &run.pay_date.to_string()),
        missing,
    ))
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct JournalLine {
    pub account: String,
    pub description: String,
    pub debit: Decimal,
    pub credit: Decimal,
}

/// The run's payroll journal for its unit. In Phase 1 it is exported for entry into Zoho Books (spec 4.6).
pub async fn journal(run: &PayrollRun) -> laravel::Result<Vec<JournalLine>> {
    let payslips = Payslip::query()
        .filter(Payslip::payroll_run_id.eq(run.id))
        .get()
        .await?;
    let accounts = journal_accounts(run.business_unit_id).await?;

    let sum = |f: &dyn Fn(&Payslip) -> Decimal| payslips.iter().map(f).sum::<Decimal>();
    let lines_sum = |p: &Payslip, codes: &[&str]| -> Decimal {
        p.deductions
            .0
            .iter()
            .filter(|l| codes.iter().any(|c| l.code == *c))
            .map(|l| l.amount.clone())
            .sum()
    };
    let recovered = |p: &Payslip, advance: bool| -> Decimal {
        p.loan_recoveries
            .0
            .iter()
            .filter(|r| r.is_advance == advance)
            .map(|r| r.recovered.clone())
            .sum()
    };

    let attendance = sum(&|p| lines_sum(p, &["NOPAY", "LATE"]));
    let gross = sum(&|p| p.gross_earnings.clone());
    let epf_ee = sum(&|p| p.epf_employee.clone());
    let epf_er = sum(&|p| p.epf_employer.clone());
    let etf = sum(&|p| p.etf.clone());
    let apit = sum(&|p| p.apit.clone());
    let loans = sum(&|p| recovered(p, false));
    let advances = sum(&|p| recovered(p, true));
    let net = sum(&|p| p.net_pay.clone());
    let total_deductions = sum(&|p| p.total_deductions.clone());
    let other =
        total_deductions - attendance.clone() - epf_ee.clone() - apit.clone() - loans.clone() - advances.clone();

    let label = run.period.strftime("%B %Y").to_string();
    let line = |purpose: &str, description: &str, debit: Decimal, credit: Decimal| JournalLine {
        account: accounts.get(purpose).cloned().unwrap_or_else(|| purpose.to_owned()),
        description: format!("{description}, {label}"),
        debit: round2(&debit),
        credit: round2(&credit),
    };

    Ok([
        line(
            "salaries_expense",
            "Salaries after no-pay and late deductions",
            gross - attendance,
            zero(),
        ),
        line("epf_expense", "Employer EPF 12%", epf_er.clone(), zero()),
        line("etf_expense", "Employer ETF 3%", etf.clone(), zero()),
        line("epf_payable", "EPF 8% + 12%", zero(), epf_ee + epf_er),
        line("etf_payable", "ETF 3%", zero(), etf),
        line("apit_payable", "APIT deducted", zero(), apit),
        line("loans_receivable", "Staff loan instalments recovered", zero(), loans),
        line("advances_receivable", "Salary advances recovered", zero(), advances),
        line("other_deductions_payable", "Other deductions", zero(), other),
        line("salaries_payable", "Net pay", zero(), net),
    ]
    .into_iter()
    .filter(|l| !l.debit.is_zero() || !l.credit.is_zero())
    .collect())
}

/// GUESS: a simplified Zoho Books manual journal import layout; check it against Zoho's import screen before use.
pub fn journal_csv(run: &PayrollRun, lines: &[JournalLine]) -> String {
    let mut csv = Csv::new();
    csv.row([
        "Journal Date",
        "Reference Number",
        "Notes",
        "Account",
        "Description",
        "Debit",
        "Credit",
        "Currency Code",
    ]);
    let notes = format!("Payroll {} ({:?})", run.period.strftime("%B %Y"), run.kind);
    for line in lines {
        csv.row([
            run.pay_date.to_string(),
            run.reference(),
            notes.clone(),
            line.account.clone(),
            line.description.clone(),
            amount_or_blank(&line.debit),
            amount_or_blank(&line.credit),
            "LKR".to_owned(),
        ]);
    }
    csv.finish()
}

pub fn cents(amount: &Decimal) -> i64 {
    (round2(amount) * Decimal::from(100)).to_i64().unwrap_or_default()
}

fn amount_or_blank(amount: &Decimal) -> String {
    if amount.is_zero() {
        String::new()
    } else {
        round2(amount).to_string()
    }
}

fn column(page: &mut Page, left: f32, right: f32, top: f32, lines: &[PayslipLine]) -> usize {
    for (index, line) in lines.iter().enumerate() {
        let y = top + index as f32 * 15.0;
        page.text(left, y, 9.0, false, &line.name);
        page.text_aligned(right, y, 9.0, false, &format(&line.amount), Align::Right);
    }
    lines.len()
}

fn masked(account: Option<&str>) -> String {
    match account {
        Some(account) if account.len() > 4 => format!("****{}", &account[account.len() - 4..]),
        Some(account) => account.to_owned(),
        None => String::new(),
    }
}

async fn journal_accounts(unit: u64) -> laravel::Result<BTreeMap<String, String>> {
    let rows = PayrollJournalAccount::query()
        .filter(PayrollJournalAccount::business_unit_id.is_null() | PayrollJournalAccount::business_unit_id.eq(unit))
        .get()
        .await?;
    let mut accounts = BTreeMap::new();
    for row in rows
        .iter()
        .filter(|r| r.business_unit_id.is_none())
        .chain(rows.iter().filter(|r| r.business_unit_id.is_some()))
    {
        accounts.insert(row.purpose.clone(), row.account_name.clone());
    }
    Ok(accounts)
}
