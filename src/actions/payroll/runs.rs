use std::collections::BTreeMap;

use laravel::db::{self, Json};
use laravel::model::{Fill, create, update};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use payroll_engine as engine;

use crate::approvals::{self, NewApproval};
use crate::audit::{self, Entry};
use crate::config::payroll::Payroll;
use crate::models::payroll::{
    ApprovalStatus, ComponentKind, Employee, Employment, LoanKind, LoanRecovery, OtRule, PayrollRun, PayrollRunInput,
    Payslip, PayslipAttendance, PayslipLeave, PayslipLine, PayslipRecovery, PayslipVariance, RunKind, RunStatus,
    SalaryComponent, SalaryRevision, StaffLoan, StatutoryRateSet, Variability,
};
use crate::models::{TransactionType, User};
use crate::support::payroll::dates::{completed_years, each_day};
use crate::support::payroll::money::{from_engine, to_engine, zero};

use super::{attendance, leave, mentor_payouts};

pub const GRATUITY: &str = "GRATUITY";

/// Works out every payslip in a draft run with the payroll engine and replaces the run's previous draft figures.
///
/// A person employed by both units is calculated across both employments (spec open decision 2), and only this
/// unit's share is stored. Off-cycle runs (bonus, arrears, correction) work out the month again with the extra pay
/// and store the difference against what locked runs already paid that month, so EPF and APIT stay right for the month.
pub async fn calculate(run: &mut PayrollRun, user: &User) -> laravel::Result<()> {
    if !run.is_editable() {
        return Err(laravel::abort_with(
            409,
            "Only a draft or rejected run can be calculated.",
        ));
    }

    let period_end = run.period.last_of_month();
    let employments = employments_in_run(run, period_end).await?;
    let employee_ids: Vec<u64> = employments.iter().map(|e| e.employee_id).collect();

    let unresolved = attendance::unresolved(&employee_ids, run.attendance_from, run.attendance_to).await?;
    if unresolved > 0 {
        invalid!(run => format!("{unresolved} attendance days in this window still need approval before the run can be calculated."));
    }

    mentor_payouts::claim(run, &employee_ids).await?;

    let book = Book::load().await?;
    let mut payslips = Vec::new();
    for employment in &employments {
        let employee = Employee::find_or_fail(employment.employee_id).await?;
        if let Some(draft) = calculate_one(run, &employee, employment, &book).await? {
            payslips.push(draft);
        }
    }

    db::transaction(async |_| {
        let before = run.clone();
        Payslip::query()
            .filter(Payslip::payroll_run_id.eq(run.id))
            .delete()
            .await?;

        let mut totals = Totals::default();
        for draft in payslips {
            totals.add(&draft);
            create!(Payslip {
                payroll_run_id: run.id,
                ..draft
            })
            .await?;
        }

        update!(run {
            status: RunStatus::Calculated,
            calculated_at: laravel::now(),
            headcount: totals.headcount,
            gross_earnings: totals.gross_earnings,
            total_deductions: totals.total_deductions,
            net_pay: totals.net_pay,
            epf_employee: totals.epf_employee,
            epf_employer: totals.epf_employer,
            etf: totals.etf,
            apit: totals.apit,
            employer_cost: totals.employer_cost,
        })
        .await?;

        audit::record(
            Some(user),
            Entry::new("payroll_run.calculated", "payroll_run", run.id)
                .unit(run.business_unit_id)
                .before(&before)
                .after(&*run),
        )
        .await?;

        Ok(())
    })
    .await
}

/// Sends a calculated run to the approval engine. The engine's outcome comes back through `approvals::apply_*`.
pub async fn submit(run: &mut PayrollRun, user: &User) -> laravel::Result<()> {
    if run.status != RunStatus::Calculated {
        return Err(laravel::abort_with(
            409,
            "Only a calculated run can be submitted for approval.",
        ));
    }

    db::transaction(async |_| {
        update!(run {
            status: RunStatus::PendingApproval
        })
        .await?;

        let request = approvals::submit(
            user,
            NewApproval {
                transaction_type: TransactionType::PayrollRun,
                business_unit_id: run.business_unit_id,
                amount: run.net_pay.clone(),
                subject_type: "payroll_run".into(),
                subject_id: Some(run.id),
                summary: format!(
                    "{:?} payroll for {}: {} staff, net pay LKR {}",
                    run.kind,
                    run.period.strftime("%B %Y"),
                    run.headcount,
                    run.net_pay
                ),
                payload: serde_json::json!({
                    "period": run.period,
                    "kind": run.kind,
                    "headcount": run.headcount,
                    "gross_earnings": run.gross_earnings,
                    "net_pay": run.net_pay,
                    "employer_cost": run.employer_cost,
                }),
            },
        )
        .await?;

        run.refresh().await?;
        if run.approval_request_id.is_none() {
            update!(run {
                approval_request_id: request.id
            })
            .await?;
        }

        audit::record(
            Some(user),
            Entry::new("payroll_run.submitted", "payroll_run", run.id).unit(run.business_unit_id),
        )
        .await?;

        Ok(())
    })
    .await
}

/// Locks an approved run: from here only a correction run changes it. Loan and advance recoveries are booked against
/// their balances, and the run's payslips, bank file, returns and journal are released (spec 4.5, 4.6).
pub async fn lock(run: &mut PayrollRun, user: &User) -> laravel::Result<()> {
    if run.status != RunStatus::Approved {
        return Err(laravel::abort_with(409, "Only an approved run can be locked."));
    }

    db::transaction(async |_| {
        let before = run.clone();
        let payslips = Payslip::query()
            .filter(Payslip::payroll_run_id.eq(run.id))
            .get()
            .await?;

        for recovery in payslips.iter().flat_map(|p| p.loan_recoveries.0.iter()) {
            let mut loan = StaffLoan::query()
                .filter(StaffLoan::id.eq(recovery.staff_loan_id))
                .lock_for_update()
                .first_or_fail()
                .await?;
            let balance = loan.balance.clone() - recovery.recovered.clone();
            update!(loan {
                balance: balance.clone()
            })
            .await?;
            create!(LoanRecovery {
                staff_loan_id: loan.id,
                payroll_run_id: run.id,
                amount: &recovery.recovered,
                closing_balance: balance,
            })
            .await?;
        }

        mentor_payouts::mark_paid(run).await?;

        update!(run {
            status: RunStatus::Locked,
            locked_at: laravel::now()
        })
        .await?;

        audit::record(
            Some(user),
            Entry::new("payroll_run.locked", "payroll_run", run.id)
                .unit(run.business_unit_id)
                .before(&before)
                .after(&*run),
        )
        .await?;

        Ok(())
    })
    .await
}

/// The rate book, salary component catalogue and multi-unit policy used for every payslip in a run.
struct Book {
    catalogue: engine::Catalogue,
    components: BTreeMap<String, SalaryComponent>,
    rates: engine::RateBook,
    policy: engine::MultiUnitPolicy,
    variance_threshold: Decimal,
}

impl Book {
    async fn load() -> laravel::Result<Book> {
        let components = SalaryComponent::all().await?;
        let catalogue = engine::Catalogue::new(components.iter().map(component_def));
        let rates = engine::RateBook::new(StatutoryRateSet::all().await?.iter().map(rate_set).collect());
        let config = Payroll::current();
        let policy = match config.multi_unit_policy.as_str() {
            "per_unit" => engine::MultiUnitPolicy::PerUnit,
            _ => engine::MultiUnitPolicy::CombinedThenSplit,
        };

        Ok(Book {
            catalogue,
            components: components.into_iter().map(|c| (c.code.clone(), c)).collect(),
            rates,
            policy,
            variance_threshold: Decimal::from(config.variance_threshold as i64),
        })
    }
}

/// The employments this run pays: everyone active in the unit that month for a regular run, the leaver for a final
/// settlement, and everyone with an input for other off-cycle runs.
async fn employments_in_run(run: &PayrollRun, period_end: Date) -> laravel::Result<Vec<Employment>> {
    let mut query = Employment::query()
        .filter(Employment::business_unit_id.eq(run.business_unit_id))
        .filter(Employment::starts_on.le(period_end))
        .filter(Employment::ends_on.is_null() | Employment::ends_on.ge(run.period));

    query = match run.kind {
        RunKind::Regular => {
            let settled = settled_employee_ids(run).await?;
            query.filter(Employment::employee_id.is_not_in(settled))
        }
        RunKind::FinalSettlement => query.filter(Employment::employee_id.eq(run.employee_id.unwrap_or_default())),
        _ => {
            let with_input = PayrollRunInput::query()
                .filter(PayrollRunInput::payroll_run_id.eq(run.id))
                .pluck(PayrollRunInput::employee_id)
                .await?;
            query.filter(Employment::employee_id.is_in(with_input))
        }
    };

    let employments = query.order_by(Employment::id.asc()).get().await?;
    let mut active = Vec::new();
    for employment in employments {
        let employee = Employee::find_or_fail(employment.employee_id).await?;
        if employee.joined_on <= period_end && employee.last_working_day.is_none_or(|last| last >= run.period) {
            active.push(employment);
        }
    }
    Ok(active)
}

async fn settled_employee_ids(run: &PayrollRun) -> laravel::Result<Vec<u64>> {
    Ok(PayrollRun::query()
        .filter(PayrollRun::business_unit_id.eq(run.business_unit_id))
        .filter(PayrollRun::period.eq(run.period))
        .filter(PayrollRun::kind.eq(RunKind::FinalSettlement))
        .filter(PayrollRun::status.eq(RunStatus::Locked))
        .pluck(PayrollRun::employee_id)
        .await?
        .into_iter()
        .flatten()
        .collect())
}

/// One person's payslip in this run, or `None` when their employment here has no approved salary yet.
async fn calculate_one(
    run: &PayrollRun,
    employee: &Employee,
    employment: &Employment,
    book: &Book,
) -> laravel::Result<Option<DraftPayslip>> {
    let period_end = run.period.last_of_month();
    let mut warnings = Vec::new();

    let all_employments: Vec<Employment> = Employment::query()
        .filter(Employment::employee_id.eq(employee.id))
        .order_by(Employment::id.asc())
        .get()
        .await?
        .into_iter()
        .filter(|e| e.starts_on <= period_end && e.ends_on.is_none_or(|end| end >= run.period))
        .collect();

    let summary = attendance::summary(employee, run.attendance_from, run.attendance_to).await?;
    let leave = leave::in_window(employee, run.attendance_from, run.attendance_to).await?;
    let outside_employment = days_outside_employment(employee, run.period, period_end);

    let mut units = Vec::new();
    let mut ot_assigned = false;
    let mut ordered = all_employments.clone();
    ordered.sort_by_key(|e| e.id != employment.id);
    for other in &ordered {
        let Some(revision) = SalaryRevision::in_force(other.id, period_end).await? else {
            if other.id == employment.id {
                return Ok(None);
            }
            warnings.push(format!(
                "No approved salary in unit {} this month; it is left out of the combined figures.",
                other.business_unit_id
            ));
            continue;
        };

        let mut lines: Vec<engine::PayLine> = revision
            .lines
            .0
            .iter()
            .map(|l| engine::PayLine::new(&l.component, to_engine(&l.amount)))
            .collect();
        lines.extend(variable_lines(run, employee, other, &mut warnings).await?);
        if run.kind == RunKind::FinalSettlement && other.business_unit_id == run.business_unit_id {
            lines.extend(gratuity(employee, other, &lines, period_end, &mut warnings));
        }

        let rules = pay_rules(other, employee, run)?;
        let ot_hours = if !ot_assigned && other.ot_rule != OtRule::NotEligible {
            ot_assigned = true;
            to_engine(&summary.ot_hours)
        } else {
            rust_decimal::Decimal::ZERO
        };

        units.push(engine::UnitEmployment {
            unit: other.business_unit_id.to_string(),
            lines,
            attendance: engine::AttendanceSummary {
                absent_days: to_engine(&summary.absent_days) + outside_employment,
                unpaid_leave_days: to_engine(&leave.unpaid_days),
                late_minutes: to_engine(&summary.late_minutes),
                ot_hours,
            },
            rules,
        });
    }

    let loans = if run.kind.is_off_cycle() && run.kind != RunKind::FinalSettlement {
        Vec::new()
    } else {
        recoverable_loans(run, employee, &all_employments, period_end).await?
    };

    let input = engine::EmployeePayInput {
        employee_id: employee.id.to_string(),
        period: engine::PayPeriod::new(i32::from(run.period.year()), run.period.month() as u32),
        employments: units,
        leave_taken: leave
            .taken
            .iter()
            .map(|(code, days)| engine::LeaveTaken {
                leave_type: code.clone(),
                days: to_engine(days),
            })
            .collect(),
        leave_balances: leave
            .available
            .iter()
            .map(|(code, days)| engine::LeaveBalance {
                leave_type: code.clone(),
                available: to_engine(days),
            })
            .collect(),
        loans: loans
            .iter()
            .filter(|l| l.kind == LoanKind::Loan)
            .map(|l| engine_loan(l, run, employee, period_end))
            .collect(),
        advances: loans
            .iter()
            .filter(|l| l.kind == LoanKind::Advance)
            .map(|l| engine::Advance {
                id: l.id.to_string(),
                unit: l.business_unit_id.to_string(),
                outstanding: to_engine(&l.balance),
            })
            .collect(),
    };

    let result = engine::calculate(&input, &book.catalogue, &book.rates, book.policy)
        .map_err(|error| laravel::abort_with(422, format!("{}: {error}", employee.full_name)))?;
    let unit_key = employment.business_unit_id.to_string();
    let unit = result
        .unit(&unit_key)
        .expect("the run's employment is calculated")
        .clone();

    warnings.extend(result.warnings.iter().cloned());

    let mut payslip = draft_payslip(
        employee,
        employment,
        &unit,
        &result,
        &summary,
        &leave.unpaid_days,
        outside_employment,
    );
    payslip.warnings = Json(warnings);

    if run.kind.is_off_cycle() && run.kind != RunKind::FinalSettlement {
        subtract_paid(run, &mut payslip, book).await?;
    } else {
        payslip.variance = Json(variance(run, employee, &payslip, &book.variance_threshold).await?);
    }

    Ok(Some(payslip))
}

/// This run's inputs for the run's own employment. For a person's other employment, the inputs of that unit's
/// regular run this month, so both units see the same combined pay.
async fn variable_lines(
    run: &PayrollRun,
    employee: &Employee,
    employment: &Employment,
    warnings: &mut Vec<String>,
) -> laravel::Result<Vec<engine::PayLine>> {
    let mut run_ids = Vec::new();

    if employment.business_unit_id == run.business_unit_id {
        run_ids.push(run.id);
        if run.kind.is_off_cycle() && run.kind != RunKind::FinalSettlement {
            run_ids.extend(locked_run_ids(run.business_unit_id, run.period).await?);
        }
    } else {
        let other = PayrollRun::query()
            .filter(PayrollRun::business_unit_id.eq(employment.business_unit_id))
            .filter(PayrollRun::period.eq(run.period))
            .filter(PayrollRun::kind.eq(RunKind::Regular))
            .first()
            .await?;
        match other {
            Some(other) => run_ids.push(other.id),
            None => warnings.push(format!(
                "Unit {} has no run for this month yet; its variable pay is taken as zero in the combined figures.",
                employment.business_unit_id
            )),
        }
    }

    let mut lines: Vec<engine::PayLine> = PayrollRunInput::query()
        .filter(PayrollRunInput::payroll_run_id.is_in(run_ids.clone()))
        .filter(PayrollRunInput::employee_id.eq(employee.id))
        .get()
        .await?
        .iter()
        .map(|input| engine::PayLine::new(&input.component_code, to_engine(&input.amount)))
        .collect();

    let mentor = mentor_payouts::amount(&run_ids, employee.id).await?;
    if !mentor.is_zero() {
        lines.push(engine::PayLine::new(mentor_payouts::COMPONENT, mentor));
    }
    Ok(lines)
}

/// Gratuity at exit (decision 6): half a month's basic for each completed year, once the leaver has served the
/// minimum years. GUESS: the base is this unit's basic salary on the payslip, and service counts from `joined_on`.
fn gratuity(
    employee: &Employee,
    employment: &Employment,
    lines: &[engine::PayLine],
    period_end: Date,
    warnings: &mut Vec<String>,
) -> Option<engine::PayLine> {
    let left_on = employee.last_working_day.or(employment.ends_on).unwrap_or(period_end);
    let years = completed_years(employee.joined_on, left_on);
    if years < Payroll::current().gratuity_min_years as i32 {
        return None;
    }
    let basic: rust_decimal::Decimal = lines.iter().filter(|l| l.component == "BASIC").map(|l| l.amount).sum();
    let amount = (basic * rust_decimal::Decimal::from(years) / rust_decimal::Decimal::from(2)).round_dp(2);
    warnings.push(format!(
        "Gratuity: {years} completed years at half of {basic} basic each."
    ));
    Some(engine::PayLine::new(GRATUITY, amount))
}

async fn locked_run_ids(unit: u64, period: Date) -> laravel::Result<Vec<u64>> {
    PayrollRun::query()
        .filter(PayrollRun::business_unit_id.eq(unit))
        .filter(PayrollRun::period.eq(period))
        .filter(PayrollRun::status.eq(RunStatus::Locked))
        .pluck(PayrollRun::id)
        .await
}

async fn recoverable_loans(
    run: &PayrollRun,
    employee: &Employee,
    employments: &[Employment],
    period_end: Date,
) -> laravel::Result<Vec<StaffLoan>> {
    let units: Vec<u64> = employments.iter().map(|e| e.business_unit_id).collect();
    let loans = StaffLoan::query()
        .filter(StaffLoan::employee_id.eq(employee.id))
        .filter(StaffLoan::status.eq(ApprovalStatus::Approved))
        .filter(StaffLoan::recover_from.le(period_end))
        .filter(StaffLoan::business_unit_id.is_in(units))
        .get()
        .await?;
    Ok(loans
        .into_iter()
        .filter(|loan| loan.balance > zero())
        .filter(|loan| loan.business_unit_id == run.business_unit_id || run.kind == RunKind::Regular)
        .collect())
}

fn engine_loan(loan: &StaffLoan, run: &PayrollRun, employee: &Employee, period_end: Date) -> engine::Loan {
    let leaving = employee.last_working_day.is_some_and(|last| last <= period_end);
    engine::Loan {
        id: loan.id.to_string(),
        unit: loan.business_unit_id.to_string(),
        balance: to_engine(&loan.balance),
        instalment: to_engine(&loan.instalment),
        settle_in_full: loan.settle_in_full || leaving || run.kind == RunKind::FinalSettlement,
    }
}

/// GUESS(input 11): calendar days of the month before joining or after the last working day count as no-pay days.
fn days_outside_employment(employee: &Employee, period: Date, period_end: Date) -> rust_decimal::Decimal {
    let outside = each_day(period, period_end)
        .filter(|day| !employee.is_employed_on(*day))
        .count();
    rust_decimal::Decimal::from(outside)
}

fn pay_rules(
    employment: &Employment,
    employee: &Employee,
    run: &PayrollRun,
) -> laravel::Result<engine::AttendanceRules> {
    let hours = to_engine(&employment.hours_per_day);
    let divisor = match employment.no_pay_divisor.as_str() {
        "working_days" => {
            let working = each_day(run.period, run.period.last_of_month())
                .filter(|day| !employee.is_off_day(*day))
                .count();
            engine::NoPayDivisor::WorkingDays(rust_decimal::Decimal::from(working))
        }
        fixed => engine::NoPayDivisor::Fixed(fixed.parse().map_err(|_| {
            laravel::abort_with(
                422,
                format!(
                    "Employment {} has an unreadable no-pay divisor `{fixed}`.",
                    employment.id
                ),
            )
        })?),
    };
    let rate = |value: &Option<Decimal>| value.as_ref().map(to_engine).unwrap_or_default();

    Ok(engine::AttendanceRules {
        no_pay_divisor: divisor,
        late: match employment.late_rule {
            crate::models::payroll::LateRule::None => engine::LateRule::None,
            crate::models::payroll::LateRule::PerMinuteOfBasic => {
                engine::LateRule::PerMinuteOfRateBase { hours_per_day: hours }
            }
            crate::models::payroll::LateRule::FlatPerMinute => {
                engine::LateRule::FlatPerMinute(rate(&employment.late_rate))
            }
        },
        ot: match employment.ot_rule {
            OtRule::NotEligible => engine::OtRule::NotEligible,
            OtRule::MultipleOfHourly => engine::OtRule::MultipleOfHourly {
                multiplier: employment
                    .ot_rate
                    .as_ref()
                    .map(to_engine)
                    .unwrap_or(rust_decimal::Decimal::new(15, 1)),
                hours_per_day: hours,
            },
            OtRule::FixedHourly => engine::OtRule::FixedHourly(rate(&employment.ot_rate)),
        },
    })
}

fn draft_payslip(
    employee: &Employee,
    employment: &Employment,
    unit: &engine::UnitPay,
    result: &engine::EmployeePayResult,
    summary: &attendance::Summary,
    unpaid_leave: &Decimal,
    outside_employment: rust_decimal::Decimal,
) -> DraftPayslip {
    let lines = |lines: &[engine::ResultLine]| {
        lines
            .iter()
            .map(|l| PayslipLine {
                code: l.code.clone(),
                name: l.name.clone(),
                amount: from_engine(l.amount),
            })
            .collect()
    };

    DraftPayslip {
        employee_id: employee.id,
        employment_id: employment.id,
        business_unit_id: employment.business_unit_id,
        earnings: Json(lines(&unit.earnings)),
        deductions: Json(lines(&unit.deductions)),
        gross_earnings: from_engine(unit.gross_earnings),
        no_pay_days: from_engine(unit.no_pay_days),
        epf_base: from_engine(unit.epf_base),
        apit_base: from_engine(unit.apit_base),
        epf_employee: from_engine(unit.epf_employee),
        apit: from_engine(unit.apit),
        epf_employer: from_engine(unit.epf_employer),
        etf: from_engine(unit.etf),
        total_deductions: from_engine(unit.total_deductions),
        net_pay: from_engine(unit.net_pay),
        employer_cost: from_engine(unit.employer_cost),
        loan_recoveries: Json(
            result
                .loan_recoveries
                .iter()
                .filter(|r| r.unit == employment.business_unit_id.to_string() && !r.recovered.is_zero())
                .map(|r| PayslipRecovery {
                    staff_loan_id: r.id.parse().unwrap_or_default(),
                    is_advance: r.is_advance,
                    recovered: from_engine(r.recovered),
                    closing_balance: from_engine(r.closing_balance),
                })
                .collect(),
        ),
        leave: Json(
            result
                .leave
                .iter()
                .map(|l| PayslipLeave {
                    leave_type: l.leave_type.clone(),
                    taken: from_engine(l.taken),
                    paid: from_engine(l.paid),
                    unpaid: from_engine(l.unpaid),
                    closing_balance: from_engine(l.closing_balance),
                })
                .collect(),
        ),
        attendance: Json(PayslipAttendance {
            absent_days: summary.absent_days.clone() + from_engine(outside_employment),
            unpaid_leave_days: unpaid_leave.clone(),
            late_minutes: summary.late_minutes.clone(),
            ot_hours: summary.ot_hours.clone(),
        }),
        variance: Json(Vec::new()),
        warnings: Json(Vec::new()),
    }
}

/// A payslip before it belongs to a run.
#[derive(Clone, Fill)]
#[fills(Payslip)]
struct DraftPayslip {
    employee_id: u64,
    employment_id: u64,
    business_unit_id: u64,
    earnings: Json<Vec<PayslipLine>>,
    deductions: Json<Vec<PayslipLine>>,
    gross_earnings: Decimal,
    no_pay_days: Decimal,
    epf_base: Decimal,
    apit_base: Decimal,
    epf_employee: Decimal,
    apit: Decimal,
    epf_employer: Decimal,
    etf: Decimal,
    total_deductions: Decimal,
    net_pay: Decimal,
    employer_cost: Decimal,
    loan_recoveries: Json<Vec<PayslipRecovery>>,
    leave: Json<Vec<PayslipLeave>>,
    attendance: Json<PayslipAttendance>,
    variance: Json<Vec<PayslipVariance>>,
    warnings: Json<Vec<String>>,
}

#[derive(Default)]
struct Totals {
    headcount: i32,
    gross_earnings: Decimal,
    total_deductions: Decimal,
    net_pay: Decimal,
    epf_employee: Decimal,
    epf_employer: Decimal,
    etf: Decimal,
    apit: Decimal,
    employer_cost: Decimal,
}

impl Totals {
    fn add(&mut self, p: &DraftPayslip) {
        self.headcount += 1;
        self.gross_earnings = self.gross_earnings.clone() + p.gross_earnings.clone();
        self.total_deductions = self.total_deductions.clone() + p.total_deductions.clone();
        self.net_pay = self.net_pay.clone() + p.net_pay.clone();
        self.epf_employee = self.epf_employee.clone() + p.epf_employee.clone();
        self.epf_employer = self.epf_employer.clone() + p.epf_employer.clone();
        self.etf = self.etf.clone() + p.etf.clone();
        self.apit = self.apit.clone() + p.apit.clone();
        self.employer_cost = self.employer_cost.clone() + p.employer_cost.clone();
    }
}

/// Turns a recalculated month into the extra an off-cycle run pays: this run's own inputs as earnings and deductions,
/// plus the change in EPF, ETF and APIT against the locked payslips already paid this month.
async fn subtract_paid(run: &PayrollRun, payslip: &mut DraftPayslip, book: &Book) -> laravel::Result<()> {
    let locked = locked_run_ids(run.business_unit_id, run.period).await?;
    let paid = Payslip::query()
        .filter(Payslip::payroll_run_id.is_in(locked))
        .filter(Payslip::employee_id.eq(payslip.employee_id))
        .get()
        .await?;
    let sum = |field: fn(&Payslip) -> &Decimal| paid.iter().map(|p| field(p).clone()).sum::<Decimal>();

    let inputs = PayrollRunInput::query()
        .filter(PayrollRunInput::payroll_run_id.eq(run.id))
        .filter(PayrollRunInput::employee_id.eq(payslip.employee_id))
        .get()
        .await?;
    let mut earnings = Vec::new();
    let mut other_deductions = Vec::new();
    for input in &inputs {
        let Some(component) = book.components.get(&input.component_code) else {
            continue;
        };
        let line = PayslipLine {
            code: component.code.clone(),
            name: component.name.clone(),
            amount: input.amount.clone(),
        };
        match component.kind {
            ComponentKind::Earning => earnings.push(line),
            ComponentKind::Deduction => other_deductions.push(line),
        }
    }

    payslip.epf_base = payslip.epf_base.clone() - sum(|p| &p.epf_base);
    payslip.apit_base = payslip.apit_base.clone() - sum(|p| &p.apit_base);
    payslip.epf_employee = payslip.epf_employee.clone() - sum(|p| &p.epf_employee);
    payslip.apit = payslip.apit.clone() - sum(|p| &p.apit);
    payslip.epf_employer = payslip.epf_employer.clone() - sum(|p| &p.epf_employer);
    payslip.etf = payslip.etf.clone() - sum(|p| &p.etf);

    let mut deductions = Vec::new();
    if !payslip.epf_employee.is_zero() {
        deductions.push(PayslipLine {
            code: "EPF".into(),
            name: "EPF employee".into(),
            amount: payslip.epf_employee.clone(),
        });
    }
    if !payslip.apit.is_zero() {
        deductions.push(PayslipLine {
            code: "APIT".into(),
            name: "APIT".into(),
            amount: payslip.apit.clone(),
        });
    }
    deductions.extend(other_deductions);

    payslip.gross_earnings = earnings.iter().map(|l| l.amount.clone()).sum();
    payslip.total_deductions = deductions.iter().map(|l| l.amount.clone()).sum();
    payslip.net_pay = payslip.gross_earnings.clone() - payslip.total_deductions.clone();
    payslip.employer_cost = payslip.gross_earnings.clone() + payslip.epf_employer.clone() + payslip.etf.clone();
    payslip.no_pay_days = zero();
    payslip.earnings = Json(earnings);
    payslip.deductions = Json(deductions);
    payslip.loan_recoveries = Json(Vec::new());
    payslip.leave = Json(Vec::new());

    Ok(())
}

/// Change in each headline figure against last month's locked regular payslip, so outliers stand out (spec 4.5).
async fn variance(
    run: &PayrollRun,
    employee: &Employee,
    payslip: &DraftPayslip,
    threshold: &Decimal,
) -> laravel::Result<Vec<PayslipVariance>> {
    let Some(previous_period) = run.period.yesterday().ok().map(|d| d.first_of_month()) else {
        return Ok(Vec::new());
    };
    let previous_runs = PayrollRun::query()
        .filter(PayrollRun::business_unit_id.eq(run.business_unit_id))
        .filter(PayrollRun::period.eq(previous_period))
        .filter(PayrollRun::kind.eq(RunKind::Regular))
        .filter(PayrollRun::status.eq(RunStatus::Locked))
        .pluck(PayrollRun::id)
        .await?;
    let Some(previous) = Payslip::query()
        .filter(Payslip::payroll_run_id.is_in(previous_runs))
        .filter(Payslip::employee_id.eq(employee.id))
        .first()
        .await?
    else {
        return Ok(Vec::new());
    };

    let hundred = Decimal::from(100);
    Ok([
        ("gross_earnings", &previous.gross_earnings, &payslip.gross_earnings),
        ("epf_employee", &previous.epf_employee, &payslip.epf_employee),
        ("apit", &previous.apit, &payslip.apit),
        (
            "total_deductions",
            &previous.total_deductions,
            &payslip.total_deductions,
        ),
        ("net_pay", &previous.net_pay, &payslip.net_pay),
        ("employer_cost", &previous.employer_cost, &payslip.employer_cost),
    ]
    .into_iter()
    .map(|(field, previous, current)| {
        let change = current.clone() - previous.clone();
        let outlier = if previous.is_zero() {
            !current.is_zero()
        } else {
            change.abs() * hundred.clone() / previous.abs() >= *threshold
        };
        PayslipVariance {
            field: field.into(),
            previous: previous.clone(),
            current: current.clone(),
            change,
            outlier,
        }
    })
    .collect())
}

fn component_def(component: &SalaryComponent) -> engine::ComponentDef {
    engine::ComponentDef {
        code: component.code.clone(),
        name: component.name.clone(),
        kind: match component.kind {
            ComponentKind::Earning => engine::ComponentKind::Earning,
            ComponentKind::Deduction => engine::ComponentKind::Deduction,
        },
        epf_etf_liable: component.epf_etf_liable,
        apit_taxable: component.apit_taxable,
        variability: match component.variability {
            Variability::Fixed => engine::Variability::Fixed,
            Variability::Variable => engine::Variability::Variable,
        },
        prorated_by_attendance: component.prorated_by_attendance,
        in_rate_base: component.in_rate_base,
        regular: component.regular,
    }
}

pub(crate) fn rate_set(set: &StatutoryRateSet) -> engine::StatutoryRates {
    engine::StatutoryRates {
        effective_from: engine::PayPeriod::new(i32::from(set.effective_from.year()), set.effective_from.month() as u32),
        label: set.label.clone(),
        epf_employee: to_engine(&set.epf_employee),
        epf_employer: to_engine(&set.epf_employer),
        etf_employer: to_engine(&set.etf_employer),
        apit_annual: set
            .apit_bands
            .0
            .iter()
            .map(|band| engine::ApitBand {
                up_to: band.up_to.as_ref().map(to_engine),
                rate: to_engine(&band.rate),
            })
            .collect(),
        rounding: if set.rounding == "rupee" {
            engine::Rounding::Rupee
        } else {
            engine::Rounding::Cents
        },
    }
}
