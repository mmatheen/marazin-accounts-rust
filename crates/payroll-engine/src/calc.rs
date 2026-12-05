use rust_decimal::Decimal;

use crate::attendance::{
    AttendanceRules, AttendanceSummary, LateRule, LeaveBalance, LeaveTaken, LeaveUsage, OtRule, apply_leave,
};
use crate::component::{Catalogue, ComponentDef, ComponentKind};
use crate::error::PayrollError;
use crate::loans::{Advance, Loan, LoanRecovery};
use crate::money::{allocate, cents};
use crate::period::PayPeriod;
use crate::rates::{RateBook, StatutoryRates};

/// How EPF and APIT are worked out for a person employed by both units.
///
/// GUESS(open decision 2): the spec recommends `CombinedThenSplit` because
/// Marazin is one employer. It is the default until the Head of Finance
/// confirms. `PerUnit` is kept so the two can be compared on real data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MultiUnitPolicy {
    /// EPF/ETF and APIT on the person's combined pay, then each amount split
    /// across units in proportion to that unit's EPF base or APIT base.
    #[default]
    CombinedThenSplit,
    /// Each unit's pay treated on its own (each unit gets the full APIT relief).
    PerUnit,
}

/// One salary component amount for the month, before attendance effects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayLine {
    pub component: String,
    pub amount: Decimal,
}

impl PayLine {
    pub fn new(component: &str, amount: Decimal) -> Self {
        Self {
            component: component.into(),
            amount,
        }
    }
}

/// One employment record: the person's pay in one business unit (spec 4.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitEmployment {
    pub unit: String,
    pub lines: Vec<PayLine>,
    pub attendance: AttendanceSummary,
    pub rules: AttendanceRules,
}

/// Everything the engine needs for one person and one month.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmployeePayInput {
    pub employee_id: String,
    pub period: PayPeriod,
    pub employments: Vec<UnitEmployment>,
    /// Approved leave this month. Leave belongs to the person, so days beyond
    /// the balance become no-pay days in every employment record.
    pub leave_taken: Vec<LeaveTaken>,
    pub leave_balances: Vec<LeaveBalance>,
    pub loans: Vec<Loan>,
    pub advances: Vec<Advance>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultLine {
    pub code: String,
    pub name: String,
    pub amount: Decimal,
}

/// The payslip figures for one employment record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitPay {
    pub unit: String,
    pub earnings: Vec<ResultLine>,
    pub deductions: Vec<ResultLine>,
    pub gross_earnings: Decimal,
    pub no_pay_days: Decimal,
    pub epf_base: Decimal,
    pub apit_base: Decimal,
    pub epf_employee: Decimal,
    pub apit: Decimal,
    pub epf_employer: Decimal,
    pub etf: Decimal,
    pub total_deductions: Decimal,
    pub net_pay: Decimal,
    /// Earnings after no-pay and late deductions, plus EPF 12% and ETF 3%.
    pub employer_cost: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PayTotals {
    pub gross_earnings: Decimal,
    pub epf_base: Decimal,
    pub apit_base: Decimal,
    pub epf_employee: Decimal,
    pub apit: Decimal,
    pub epf_employer: Decimal,
    pub etf: Decimal,
    pub total_deductions: Decimal,
    pub net_pay: Decimal,
    pub employer_cost: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmployeePayResult {
    pub employee_id: String,
    pub period: PayPeriod,
    pub rates_label: String,
    pub units: Vec<UnitPay>,
    pub totals: PayTotals,
    pub leave: Vec<LeaveUsage>,
    pub loan_recoveries: Vec<LoanRecovery>,
    /// Things a payroll officer should look at before approving.
    pub warnings: Vec<String>,
}

impl EmployeePayResult {
    pub fn unit(&self, unit: &str) -> Option<&UnitPay> {
        self.units.iter().find(|u| u.unit == unit)
    }
}

/// Intermediate figures for one employment before statutory amounts.
struct Draft {
    unit: String,
    earnings: Vec<ResultLine>,
    attendance_deductions: Vec<ResultLine>,
    other_deductions: Vec<ResultLine>,
    gross: Decimal,
    reductions: Decimal,
    no_pay_days: Decimal,
    epf_base: Decimal,
    apit_base: Decimal,
}

fn pct(rate: Decimal) -> String {
    format!("{}%", (rate * Decimal::from(100)).normalize())
}

fn line(code: &str, name: &str, amount: Decimal) -> ResultLine {
    ResultLine {
        code: code.into(),
        name: name.into(),
        amount,
    }
}

fn non_negative(what: &str, v: Decimal) -> Result<(), PayrollError> {
    if v.is_sign_negative() && !v.is_zero() {
        return Err(PayrollError::InvalidInput(format!("{what} is negative ({v})")));
    }
    Ok(())
}

fn draft_employment(
    emp: &UnitEmployment,
    leave_no_pay_days: Decimal,
    catalogue: &Catalogue,
    warnings: &mut Vec<String>,
) -> Result<Draft, PayrollError> {
    let divisor = emp.rules.no_pay_divisor.days();
    if divisor <= Decimal::ZERO {
        return Err(PayrollError::InvalidInput(format!(
            "no-pay divisor for {} must be positive",
            emp.unit
        )));
    }
    let a = &emp.attendance;
    for (what, v) in [
        ("absent days", a.absent_days),
        ("unpaid leave days", a.unpaid_leave_days),
        ("late minutes", a.late_minutes),
        ("OT hours", a.ot_hours),
    ] {
        non_negative(what, v)?;
    }

    let mut earnings: Vec<(&ComponentDef, Decimal)> = Vec::new();
    let mut other_deductions = Vec::new();
    for l in &emp.lines {
        non_negative(&format!("amount for {}", l.component), l.amount)?;
        let def = catalogue.get(&l.component)?;
        let amount = cents(l.amount);
        match def.kind {
            ComponentKind::Earning => earnings.push((def, amount)),
            ComponentKind::Deduction => other_deductions.push(line(&def.code, &def.name, amount)),
        }
    }

    let rate_base: Decimal = earnings.iter().filter(|(d, _)| d.in_rate_base).map(|(_, a)| *a).sum();

    // Overtime.
    let ot_amount = match emp.rules.ot {
        OtRule::NotEligible => {
            if !a.ot_hours.is_zero() {
                warnings.push(format!(
                    "{}: {} OT hours ignored, employee is not OT eligible",
                    emp.unit, a.ot_hours
                ));
            }
            Decimal::ZERO
        }
        OtRule::MultipleOfHourly {
            multiplier,
            hours_per_day,
        } => cents(rate_base / divisor / hours_per_day * multiplier * a.ot_hours),
        OtRule::FixedHourly(rate) => cents(rate * a.ot_hours),
    };
    if ot_amount > Decimal::ZERO {
        let def = catalogue.get(Catalogue::OT)?;
        if def.kind != ComponentKind::Earning {
            return Err(PayrollError::WrongComponentKind {
                code: def.code.clone(),
                expected: "earning",
            });
        }
        earnings.push((def, ot_amount));
    }

    // No-pay: prorated components lose days / divisor of their amount.
    let no_pay_days = a.absent_days + a.unpaid_leave_days + leave_no_pay_days;
    let mut factor = no_pay_days / divisor;
    if factor > Decimal::ONE {
        warnings.push(format!(
            "{}: {} no-pay days exceed the divisor {}; capped at a full month",
            emp.unit, no_pay_days, divisor
        ));
        factor = Decimal::ONE;
    }
    let (mut no_pay, mut epf_red, mut apit_red) = (Decimal::ZERO, Decimal::ZERO, Decimal::ZERO);
    for (def, amount) in earnings.iter().filter(|(d, _)| d.prorated_by_attendance) {
        let r = *amount * factor;
        no_pay += r;
        if def.epf_etf_liable {
            epf_red += r;
        }
        if def.apit_taxable {
            apit_red += r;
        }
    }
    let no_pay = cents(no_pay);

    // Late: deducted from the rate base, spread over rate-base components.
    let late = match emp.rules.late {
        LateRule::None => Decimal::ZERO,
        LateRule::PerMinuteOfRateBase { hours_per_day } => {
            cents(rate_base / divisor / hours_per_day / Decimal::from(60) * a.late_minutes)
        }
        LateRule::FlatPerMinute(rate) => cents(rate * a.late_minutes),
    };
    if late > Decimal::ZERO {
        if rate_base.is_zero() {
            warnings.push(format!(
                "{}: late deduction has no rate-base component; EPF and APIT bases not reduced",
                emp.unit
            ));
        } else {
            for (def, amount) in earnings.iter().filter(|(d, _)| d.in_rate_base) {
                let r = late * *amount / rate_base;
                if def.epf_etf_liable {
                    epf_red += r;
                }
                if def.apit_taxable {
                    apit_red += r;
                }
            }
        }
    }

    for (def, amount) in &earnings {
        if !def.regular && def.apit_taxable && *amount > Decimal::ZERO {
            // GUESS: no lump-sum APIT table yet.
            warnings.push(format!(
                "{}: {} is a non-regular payment but was taxed as regular monthly pay; check APIT against the lump-sum table",
                emp.unit, def.name
            ));
        }
    }

    let gross: Decimal = earnings.iter().map(|(_, a)| *a).sum();
    let epf_gross: Decimal = earnings.iter().filter(|(d, _)| d.epf_etf_liable).map(|(_, a)| *a).sum();
    let apit_gross: Decimal = earnings.iter().filter(|(d, _)| d.apit_taxable).map(|(_, a)| *a).sum();

    let mut attendance_deductions = Vec::new();
    if no_pay > Decimal::ZERO {
        attendance_deductions.push(line(
            "NOPAY",
            &format!("No-pay ({} days)", no_pay_days.normalize()),
            no_pay,
        ));
    }
    if late > Decimal::ZERO {
        attendance_deductions.push(line(
            "LATE",
            &format!("Late ({} min)", a.late_minutes.normalize()),
            late,
        ));
    }

    Ok(Draft {
        unit: emp.unit.clone(),
        earnings: earnings.iter().map(|(d, a)| line(&d.code, &d.name, *a)).collect(),
        attendance_deductions,
        other_deductions,
        gross,
        reductions: no_pay + late,
        no_pay_days,
        epf_base: cents(epf_gross - epf_red).max(Decimal::ZERO),
        apit_base: cents(apit_gross - apit_red).max(Decimal::ZERO),
    })
}

struct Statutory {
    epf_employee: Vec<Decimal>,
    epf_employer: Vec<Decimal>,
    etf: Vec<Decimal>,
    apit: Vec<Decimal>,
}

fn statutory(drafts: &[Draft], rates: &StatutoryRates, policy: MultiUnitPolicy) -> Statutory {
    let r = rates.rounding;
    let epf_w: Vec<Decimal> = drafts.iter().map(|d| d.epf_base).collect();
    let apit_w: Vec<Decimal> = drafts.iter().map(|d| d.apit_base).collect();
    match policy {
        MultiUnitPolicy::CombinedThenSplit => {
            let epf_total: Decimal = epf_w.iter().copied().sum();
            let apit_total: Decimal = apit_w.iter().copied().sum();
            Statutory {
                epf_employee: allocate(r.apply(epf_total * rates.epf_employee), &epf_w, r),
                epf_employer: allocate(r.apply(epf_total * rates.epf_employer), &epf_w, r),
                etf: allocate(r.apply(epf_total * rates.etf_employer), &epf_w, r),
                apit: allocate(r.apply(rates.apit_on_monthly(apit_total)), &apit_w, r),
            }
        }
        MultiUnitPolicy::PerUnit => Statutory {
            epf_employee: epf_w.iter().map(|b| r.apply(*b * rates.epf_employee)).collect(),
            epf_employer: epf_w.iter().map(|b| r.apply(*b * rates.epf_employer)).collect(),
            etf: epf_w.iter().map(|b| r.apply(*b * rates.etf_employer)).collect(),
            apit: apit_w.iter().map(|b| r.apply(rates.apit_on_monthly(*b))).collect(),
        },
    }
}

/// Calculate one person's pay for one month across all their employment records.
pub fn calculate(
    input: &EmployeePayInput,
    catalogue: &Catalogue,
    rate_book: &RateBook,
    policy: MultiUnitPolicy,
) -> Result<EmployeePayResult, PayrollError> {
    if input.employments.is_empty() {
        return Err(PayrollError::InvalidInput(format!(
            "{} has no employment record",
            input.employee_id
        )));
    }
    let rates = rate_book.for_period(input.period)?;
    let mut warnings = Vec::new();

    for t in &input.leave_taken {
        non_negative(&format!("{} leave days", t.leave_type), t.days)?;
    }
    let (leave, leave_no_pay_days) = apply_leave(&input.leave_taken, &input.leave_balances);
    if leave_no_pay_days > Decimal::ZERO {
        warnings.push(format!(
            "{} leave days exceed the balance and are charged as no-pay",
            leave_no_pay_days.normalize()
        ));
    }

    let drafts = input
        .employments
        .iter()
        .map(|e| draft_employment(e, leave_no_pay_days, catalogue, &mut warnings))
        .collect::<Result<Vec<_>, _>>()?;
    let stat = statutory(&drafts, rates, policy);

    let mut recoveries = Vec::new();
    for loan in &input.loans {
        non_negative(&format!("loan {} balance", loan.id), loan.balance)?;
        non_negative(&format!("loan {} instalment", loan.id), loan.instalment)?;
        recoveries.push(loan.recovery());
    }
    for adv in &input.advances {
        non_negative(&format!("advance {}", adv.id), adv.outstanding)?;
        recoveries.push(adv.recovery());
    }
    for rec in &recoveries {
        if !drafts.iter().any(|d| d.unit == rec.unit) {
            return Err(PayrollError::InvalidInput(format!(
                "{} {} is recovered from unit {}, where the employee has no employment record",
                if rec.is_advance { "advance" } else { "loan" },
                rec.id,
                rec.unit
            )));
        }
    }

    let mut units = Vec::new();
    let mut totals = PayTotals::default();
    for (i, d) in drafts.into_iter().enumerate() {
        let mut deductions = d.attendance_deductions;
        let (epf_ee, apit) = (stat.epf_employee[i], stat.apit[i]);
        if epf_ee > Decimal::ZERO {
            deductions.push(line(
                "EPF",
                &format!("EPF employee ({})", pct(rates.epf_employee)),
                epf_ee,
            ));
        }
        if apit > Decimal::ZERO {
            deductions.push(line("APIT", "APIT", apit));
        }
        deductions.extend(d.other_deductions);
        for rec in recoveries
            .iter()
            .filter(|r| r.unit == d.unit && r.recovered > Decimal::ZERO)
        {
            let (code, name) = if rec.is_advance {
                (format!("ADVANCE:{}", rec.id), format!("Salary advance {}", rec.id))
            } else {
                (format!("LOAN:{}", rec.id), format!("Loan instalment {}", rec.id))
            };
            deductions.push(line(&code, &name, rec.recovered));
        }

        let total_deductions: Decimal = deductions.iter().map(|l| l.amount).sum();
        let net_pay = d.gross - total_deductions;
        if net_pay.is_sign_negative() && !net_pay.is_zero() {
            // GUESS: recoveries are never silently reduced; the officer decides.
            warnings.push(format!(
                "{}: net pay is negative ({net_pay}); reschedule a recovery before approval",
                d.unit
            ));
        }
        let employer_cost = d.gross - d.reductions + stat.epf_employer[i] + stat.etf[i];

        totals.gross_earnings += d.gross;
        totals.epf_base += d.epf_base;
        totals.apit_base += d.apit_base;
        totals.epf_employee += epf_ee;
        totals.apit += apit;
        totals.epf_employer += stat.epf_employer[i];
        totals.etf += stat.etf[i];
        totals.total_deductions += total_deductions;
        totals.net_pay += net_pay;
        totals.employer_cost += employer_cost;

        units.push(UnitPay {
            unit: d.unit,
            earnings: d.earnings,
            deductions,
            gross_earnings: d.gross,
            no_pay_days: d.no_pay_days,
            epf_base: d.epf_base,
            apit_base: d.apit_base,
            epf_employee: epf_ee,
            apit,
            epf_employer: stat.epf_employer[i],
            etf: stat.etf[i],
            total_deductions,
            net_pay,
            employer_cost,
        });
    }

    Ok(EmployeePayResult {
        employee_id: input.employee_id.clone(),
        period: input.period,
        rates_label: rates.label.clone(),
        units,
        totals,
        leave,
        loan_recoveries: recoveries,
        warnings,
    })
}
