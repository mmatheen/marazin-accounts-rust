//! Statutory returns and payroll reports (spec 4.6), built from locked runs only. Each is a plain table that the
//! handlers return as JSON or CSV.
//!
//! GUESS(input 14): the EPF, ETF and APIT layouts follow the columns of the paper returns (Form C, Form R4 and the
//! APIT Tax Table 1 schedule). Switch to the exact e-return file layouts once the current formats are shared.

use std::collections::BTreeMap;

use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use serde::Serialize;
use serde_json::{Value, json};

use crate::config::payroll::Payroll;
use crate::models::BusinessUnit;
use crate::models::payroll::{ApprovalStatus, Employee, Employment, PayrollRun, Payslip, RunStatus, StaffLoan};
use crate::support::payroll::csv::Csv;
use crate::support::payroll::dates::tax_year_start;
use crate::support::payroll::money::{round2, zero};

use super::leave;

#[derive(Debug, Serialize)]
pub struct Report {
    pub title: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
}

impl Report {
    fn new(title: impl Into<String>, columns: &[&str]) -> Self {
        Self {
            title: title.into(),
            columns: columns.iter().map(|c| (*c).to_owned()).collect(),
            rows: Vec::new(),
        }
    }

    pub fn to_csv(&self) -> String {
        let mut csv = Csv::new();
        csv.row(&self.columns);
        for row in &self.rows {
            csv.row(row.iter().map(|value| match value {
                Value::String(text) => text.clone(),
                Value::Null => String::new(),
                other => other.to_string(),
            }));
        }
        csv.finish()
    }
}

/// Per-employee totals from every locked payslip in a period (all units, since Marazin is one employer).
#[derive(Default)]
struct PersonTotals {
    gross: Decimal,
    epf_base: Decimal,
    apit_base: Decimal,
    epf_employee: Decimal,
    epf_employer: Decimal,
    etf: Decimal,
    apit: Decimal,
}

pub async fn epf_return(period: Date) -> laravel::Result<Report> {
    let config = Payroll::current();
    let mut report = Report::new(
        format!(
            "EPF contributions {} (employer {})",
            period.strftime("%B %Y"),
            config.epf_employer_no
        ),
        &[
            "Member No",
            "NIC",
            "Name",
            "Total Earnings",
            "Employee 8%",
            "Employer 12%",
            "Total Contribution",
        ],
    );
    for (employee, totals) in per_employee(period).await? {
        if totals.epf_base.is_zero() {
            continue;
        }
        report.rows.push(vec![
            json!(employee.epf_number.clone().unwrap_or_default()),
            json!(employee.nic),
            json!(employee.display_name()),
            money(&totals.epf_base),
            money(&totals.epf_employee),
            money(&totals.epf_employer),
            money(&(totals.epf_employee.clone() + totals.epf_employer.clone())),
        ]);
    }
    Ok(report)
}

pub async fn etf_return(period: Date) -> laravel::Result<Report> {
    let config = Payroll::current();
    let mut report = Report::new(
        format!(
            "ETF contributions {} (employer {})",
            period.strftime("%B %Y"),
            config.etf_employer_no
        ),
        &["Member No", "NIC", "Name", "Total Earnings", "Contribution 3%"],
    );
    for (employee, totals) in per_employee(period).await? {
        if totals.epf_base.is_zero() {
            continue;
        }
        report.rows.push(vec![
            json!(employee.epf_number.clone().unwrap_or_default()),
            json!(employee.nic),
            json!(employee.display_name()),
            money(&totals.epf_base),
            money(&totals.etf),
        ]);
    }
    Ok(report)
}

pub async fn apit_schedule(period: Date) -> laravel::Result<Report> {
    let mut report = Report::new(
        format!("APIT monthly schedule {}", period.strftime("%B %Y")),
        &[
            "Employee No",
            "NIC",
            "Name",
            "Gross Remuneration",
            "Taxable Remuneration",
            "APIT Deducted",
        ],
    );
    for (employee, totals) in per_employee(period).await? {
        report.rows.push(vec![
            json!(employee.employee_no),
            json!(employee.nic),
            json!(employee.full_name),
            money(&totals.gross),
            money(&totals.apit_base),
            money(&totals.apit),
        ]);
    }
    Ok(report)
}

/// One employee's remuneration and APIT for a year of assessment (April to March), month by month.
pub async fn apit_certificate(employee: &Employee, tax_year: i16) -> laravel::Result<Report> {
    let from = Date::new(tax_year, 4, 1)?;
    let to = Date::new(tax_year + 1, 3, 1)?;
    let runs = locked_runs_between(from, to, None).await?;
    let payslips = Payslip::query()
        .filter(Payslip::payroll_run_id.is_in(runs.keys().copied().collect::<Vec<_>>()))
        .filter(Payslip::employee_id.eq(employee.id))
        .get()
        .await?;

    let mut by_month: BTreeMap<Date, (Decimal, Decimal, Decimal)> = BTreeMap::new();
    for payslip in &payslips {
        let period = runs[&payslip.payroll_run_id].period;
        let entry = by_month.entry(period).or_insert_with(|| (zero(), zero(), zero()));
        entry.0 = entry.0.clone() + payslip.gross_earnings.clone();
        entry.1 = entry.1.clone() + payslip.apit_base.clone();
        entry.2 = entry.2.clone() + payslip.apit.clone();
    }

    let mut report = Report::new(
        format!(
            "APIT certificate {}/{} for {} ({})",
            tax_year,
            (tax_year + 1) % 100,
            employee.full_name,
            employee.nic
        ),
        &["Month", "Gross Remuneration", "Taxable Remuneration", "APIT Deducted"],
    );
    let (mut gross, mut taxable, mut apit) = (zero(), zero(), zero());
    for (period, (g, t, a)) in by_month {
        report.rows.push(vec![
            json!(period.strftime("%Y-%m").to_string()),
            money(&g),
            money(&t),
            money(&a),
        ]);
        gross += g;
        taxable += t;
        apit += a;
    }
    report
        .rows
        .push(vec![json!("Total"), money(&gross), money(&taxable), money(&apit)]);
    Ok(report)
}

pub async fn register(run: &PayrollRun) -> laravel::Result<Report> {
    let mut report = Report::new(
        format!(
            "Payroll register {} ({:?}, {:?})",
            run.period.strftime("%B %Y"),
            run.kind,
            run.status
        ),
        &[
            "Employee No",
            "Name",
            "Department",
            "Gross",
            "No-pay Days",
            "EPF 8%",
            "APIT",
            "Other Deductions",
            "Net Pay",
            "EPF 12%",
            "ETF 3%",
            "Employer Cost",
            "Warnings",
        ],
    );
    let payslips = Payslip::query()
        .filter(Payslip::payroll_run_id.eq(run.id))
        .order_by(Payslip::id.asc())
        .get()
        .await?;
    for payslip in &payslips {
        let employee = Employee::find_or_fail(payslip.employee_id).await?;
        let employment = Employment::find_or_fail(payslip.employment_id).await?;
        let other = payslip.total_deductions.clone() - payslip.epf_employee.clone() - payslip.apit.clone();
        report.rows.push(vec![
            json!(employee.employee_no),
            json!(employee.full_name),
            json!(employment.department),
            money(&payslip.gross_earnings),
            json!(payslip.no_pay_days.normalized().to_string()),
            money(&payslip.epf_employee),
            money(&payslip.apit),
            money(&other),
            money(&payslip.net_pay),
            money(&payslip.epf_employer),
            money(&payslip.etf),
            money(&payslip.employer_cost),
            json!(payslip.warnings.0.join(" | ")),
        ]);
    }
    Ok(report)
}

pub async fn cost_by_department(period: Date) -> laravel::Result<Report> {
    let runs = locked_runs_between(period, period, None).await?;
    let payslips = Payslip::query()
        .filter(Payslip::payroll_run_id.is_in(runs.keys().copied().collect::<Vec<_>>()))
        .get()
        .await?;
    let units: BTreeMap<u64, String> = BusinessUnit::all().await?.into_iter().map(|u| (u.id, u.name)).collect();

    let mut groups: BTreeMap<(String, String), (u32, Decimal, Decimal)> = BTreeMap::new();
    for payslip in &payslips {
        let employment = Employment::find_or_fail(payslip.employment_id).await?;
        let key = (
            units.get(&payslip.business_unit_id).cloned().unwrap_or_default(),
            employment.department.unwrap_or_else(|| "Unassigned".into()),
        );
        let entry = groups.entry(key).or_insert_with(|| (0, zero(), zero()));
        entry.0 += 1;
        entry.1 = entry.1.clone() + payslip.gross_earnings.clone();
        entry.2 = entry.2.clone() + payslip.employer_cost.clone();
    }

    let mut report = Report::new(
        format!("Payroll cost by unit and department {}", period.strftime("%B %Y")),
        &["Unit", "Department", "Payslips", "Gross", "Employer Cost"],
    );
    for ((unit, department), (count, gross, cost)) in groups {
        report.rows.push(vec![
            json!(unit),
            json!(department),
            json!(count),
            money(&gross),
            money(&cost),
        ]);
    }
    Ok(report)
}

pub async fn statutory_summary(period: Date) -> laravel::Result<Report> {
    let runs = locked_runs_between(period, period, None).await?;
    let units: BTreeMap<u64, String> = BusinessUnit::all().await?.into_iter().map(|u| (u.id, u.name)).collect();
    let mut report = Report::new(
        format!("Statutory summary {}", period.strftime("%B %Y")),
        &["Unit", "EPF 8%", "EPF 12%", "EPF Total", "ETF 3%", "APIT"],
    );

    let mut by_unit: BTreeMap<u64, [Decimal; 4]> = BTreeMap::new();
    for run in runs.values() {
        let entry = by_unit
            .entry(run.business_unit_id)
            .or_insert_with(|| [zero(), zero(), zero(), zero()]);
        entry[0] = entry[0].clone() + run.epf_employee.clone();
        entry[1] = entry[1].clone() + run.epf_employer.clone();
        entry[2] = entry[2].clone() + run.etf.clone();
        entry[3] = entry[3].clone() + run.apit.clone();
    }
    for (unit, [ee, er, etf, apit]) in by_unit {
        report.rows.push(vec![
            json!(units.get(&unit).cloned().unwrap_or_default()),
            money(&ee),
            money(&er),
            money(&(ee.clone() + er.clone())),
            money(&etf),
            money(&apit),
        ]);
    }
    Ok(report)
}

pub async fn loan_balances() -> laravel::Result<Report> {
    let loans = StaffLoan::query()
        .filter(StaffLoan::status.eq(ApprovalStatus::Approved))
        .order_by(StaffLoan::employee_id.asc())
        .get()
        .await?;
    let mut report = Report::new(
        "Loan and advance balances",
        &[
            "Employee No",
            "Name",
            "Kind",
            "Amount",
            "Instalment",
            "Recover From",
            "Balance",
        ],
    );
    for loan in loans.iter().filter(|l| l.balance > zero()) {
        let employee = Employee::find_or_fail(loan.employee_id).await?;
        report.rows.push(vec![
            json!(employee.employee_no),
            json!(employee.full_name),
            json!(loan.kind),
            money(&loan.amount),
            money(&loan.instalment),
            json!(loan.recover_from.to_string()),
            money(&loan.balance),
        ]);
    }
    Ok(report)
}

pub async fn leave_balances(year: i16) -> laravel::Result<Report> {
    let mut report = Report::new(
        format!("Leave balances {year}"),
        &["Employee No", "Name", "Leave Type", "Entitlement", "Taken", "Available"],
    );
    let employees = Employee::query()
        .filter(Employee::last_working_day.is_null())
        .order_by(Employee::employee_no.asc())
        .get()
        .await?;
    for employee in &employees {
        for balance in leave::balances(employee, year).await? {
            report.rows.push(vec![
                json!(employee.employee_no),
                json!(employee.full_name),
                json!(balance.name),
                json!(balance.entitlement.normalized().to_string()),
                json!(balance.taken.normalized().to_string()),
                json!(balance.available.normalized().to_string()),
            ]);
        }
    }
    Ok(report)
}

/// Year-to-date pay for one employee within the year of assessment containing `period`.
pub async fn year_to_date(employee: &Employee, period: Date) -> laravel::Result<Report> {
    let mut report = apit_certificate(employee, tax_year_start(period)).await?;
    report.title = format!(
        "Year to date for {} ({}/{})",
        employee.full_name,
        tax_year_start(period),
        (tax_year_start(period) + 1) % 100
    );
    Ok(report)
}

async fn per_employee(period: Date) -> laravel::Result<Vec<(Employee, PersonTotals)>> {
    let runs = locked_runs_between(period, period, None).await?;
    let payslips = Payslip::query()
        .filter(Payslip::payroll_run_id.is_in(runs.keys().copied().collect::<Vec<_>>()))
        .get()
        .await?;

    let mut totals: BTreeMap<u64, PersonTotals> = BTreeMap::new();
    for p in &payslips {
        let t = totals.entry(p.employee_id).or_default();
        t.gross = t.gross.clone() + p.gross_earnings.clone();
        t.epf_base = t.epf_base.clone() + p.epf_base.clone();
        t.apit_base = t.apit_base.clone() + p.apit_base.clone();
        t.epf_employee = t.epf_employee.clone() + p.epf_employee.clone();
        t.epf_employer = t.epf_employer.clone() + p.epf_employer.clone();
        t.etf = t.etf.clone() + p.etf.clone();
        t.apit = t.apit.clone() + p.apit.clone();
    }

    let employees = Employee::find_many(totals.keys().copied().collect::<Vec<_>>()).await?;
    let mut rows: Vec<(Employee, PersonTotals)> = employees
        .into_iter()
        .filter_map(|e| totals.remove(&e.id).map(|t| (e, t)))
        .collect();
    rows.sort_by(|a, b| a.0.employee_no.cmp(&b.0.employee_no));
    Ok(rows)
}

async fn locked_runs_between(from: Date, to: Date, unit: Option<u64>) -> laravel::Result<BTreeMap<u64, PayrollRun>> {
    let mut query = PayrollRun::query()
        .filter(PayrollRun::status.eq(RunStatus::Locked))
        .filter(PayrollRun::period.between(from, to));
    if let Some(unit) = unit {
        query = query.filter(PayrollRun::business_unit_id.eq(unit));
    }
    Ok(query.get().await?.into_iter().map(|run| (run.id, run)).collect())
}

fn money(amount: &Decimal) -> Value {
    json!(round2(amount).to_string())
}
