//! Worked examples, each calculated by hand first (the arithmetic is in the
//! comment above each test) and then checked against the engine.
//!
//! Rates: April 2025 table (EPF 8% / 12%, ETF 3%, APIT relief 150,000 a month).
//! These tests define their own components, so they do not depend on the
//! placeholder flags in `Catalogue::marazin_starter()`.

use payroll_engine::*;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

const ACADEMY: &str = "ACADEMY";
const SOFTWARE: &str = "SOFTWARE";

fn catalogue() -> Catalogue {
    Catalogue::new([
        ComponentDef::earning("BASIC", "Basic salary")
            .epf(true)
            .apit(true)
            .prorated(true)
            .rate_base(true),
        ComponentDef::earning("ALLOW", "Fixed allowance")
            .epf(false)
            .apit(true)
            .prorated(true),
        ComponentDef::earning("TRAVEL", "Travelling allowance")
            .epf(false)
            .apit(true),
        ComponentDef::earning("OT", "Overtime").epf(false).apit(true).variable(),
        ComponentDef::earning("BONUS", "Bonus")
            .epf(false)
            .apit(true)
            .variable()
            .non_regular(),
        ComponentDef::deduction("WELFARE", "Welfare society"),
    ])
}

fn nov_2026() -> PayPeriod {
    PayPeriod::new(2026, 11)
}

fn employment(unit: &str, lines: &[(&str, Decimal)]) -> UnitEmployment {
    UnitEmployment {
        unit: unit.into(),
        lines: lines.iter().map(|(c, a)| PayLine::new(c, *a)).collect(),
        attendance: AttendanceSummary::default(),
        rules: AttendanceRules::default(),
    }
}

fn input(employments: Vec<UnitEmployment>) -> EmployeePayInput {
    EmployeePayInput {
        employee_id: "E001".into(),
        period: nov_2026(),
        employments,
        leave_taken: vec![],
        leave_balances: vec![],
        loans: vec![],
        advances: vec![],
    }
}

fn run(i: &EmployeePayInput) -> EmployeePayResult {
    calculate(i, &catalogue(), &RateBook::sri_lanka(), MultiUnitPolicy::default()).expect("calculates")
}

fn deduction(u: &UnitPay, code: &str) -> Option<Decimal> {
    u.deductions.iter().find(|l| l.code == code).map(|l| l.amount)
}

// Basic 100,000 (EPF liable) + travel 20,000 (not EPF liable).
// EPF base 100,000: employee 8,000, employer 12,000, ETF 3,000.
// APIT base 120,000 is under the 150,000 relief: APIT 0.
// Net 120,000 - 8,000 = 112,000. Employer cost 120,000 + 15,000 = 135,000.
#[test]
fn salary_below_apit_relief() {
    let r = run(&input(vec![employment(
        ACADEMY,
        &[("BASIC", dec!(100000)), ("TRAVEL", dec!(20000))],
    )]));
    let u = r.unit(ACADEMY).unwrap();
    assert_eq!(u.gross_earnings, dec!(120000));
    assert_eq!(u.epf_base, dec!(100000));
    assert_eq!(u.epf_employee, dec!(8000));
    assert_eq!(u.epf_employer, dec!(12000));
    assert_eq!(u.etf, dec!(3000));
    assert_eq!(u.apit, dec!(0));
    assert_eq!(deduction(u, "APIT"), None);
    assert_eq!(u.net_pay, dec!(112000));
    assert_eq!(u.employer_cost, dec!(135000));
    assert!(r.warnings.is_empty());
}

// Basic 250,000 + travel 50,000. EPF base 250,000: 20,000 / 30,000 / 7,500.
// APIT on 300,000 (24% band): 300,000 x 24% - 53,500 = 18,500.
// Net 300,000 - 20,000 - 18,500 = 261,500.
#[test]
fn salary_in_24_percent_band() {
    let r = run(&input(vec![employment(
        ACADEMY,
        &[("BASIC", dec!(250000)), ("TRAVEL", dec!(50000))],
    )]));
    let u = r.unit(ACADEMY).unwrap();
    assert_eq!(u.epf_employee, dec!(20000));
    assert_eq!(u.epf_employer, dec!(30000));
    assert_eq!(u.etf, dec!(7500));
    assert_eq!(u.apit, dec!(18500));
    assert_eq!(u.net_pay, dec!(261500));
}

// Basic 500,000. APIT (36% band): 500,000 x 36% - 94,000 = 86,000. EPF 40,000.
// Net 500,000 - 40,000 - 86,000 = 374,000.
#[test]
fn salary_in_top_band() {
    let r = run(&input(vec![employment(SOFTWARE, &[("BASIC", dec!(500000))])]));
    let u = r.unit(SOFTWARE).unwrap();
    assert_eq!(u.apit, dec!(86000));
    assert_eq!(u.epf_employee, dec!(40000));
    assert_eq!(u.net_pay, dec!(374000));
}

// Basic 60,000, 2 days absent, divisor 30: no-pay 60,000 x 2/30 = 4,000.
// EPF base 56,000: employee 4,480, employer 6,720, ETF 1,680.
// Net 60,000 - 4,000 - 4,480 = 51,520. Employer cost 56,000 + 8,400 = 64,400.
#[test]
fn absence_reduces_pay_and_epf_base() {
    let mut e = employment(ACADEMY, &[("BASIC", dec!(60000))]);
    e.attendance.absent_days = dec!(2);
    let r = run(&input(vec![e]));
    let u = r.unit(ACADEMY).unwrap();
    assert_eq!(deduction(u, "NOPAY"), Some(dec!(4000)));
    assert_eq!(u.no_pay_days, dec!(2));
    assert_eq!(u.epf_base, dec!(56000));
    assert_eq!(u.epf_employee, dec!(4480));
    assert_eq!(u.epf_employer, dec!(6720));
    assert_eq!(u.etf, dec!(1680));
    assert_eq!(u.net_pay, dec!(51520));
    assert_eq!(u.employer_cost, dec!(64400));
}

// Basic 90,000 + allowance 15,000 (both prorated). 3 casual days taken with 1
// in balance: 2 days no-pay. No-pay = 90,000 x 2/30 + 15,000 x 2/30
// = 6,000 + 1,000 = 7,000. EPF base 84,000: employee 6,720.
// APIT base 98,000: 0. Net 105,000 - 7,000 - 6,720 = 91,280.
#[test]
fn leave_beyond_balance_is_no_pay() {
    let mut i = input(vec![employment(
        ACADEMY,
        &[("BASIC", dec!(90000)), ("ALLOW", dec!(15000))],
    )]);
    i.leave_taken = vec![LeaveTaken {
        leave_type: "casual".into(),
        days: dec!(3),
    }];
    i.leave_balances = vec![LeaveBalance {
        leave_type: "casual".into(),
        available: dec!(1),
    }];
    let r = run(&i);
    let u = r.unit(ACADEMY).unwrap();
    assert_eq!(deduction(u, "NOPAY"), Some(dec!(7000)));
    assert_eq!(u.epf_base, dec!(84000));
    assert_eq!(u.apit_base, dec!(98000));
    assert_eq!(u.epf_employee, dec!(6720));
    assert_eq!(u.net_pay, dec!(91280));
    assert_eq!(r.leave[0].paid, dec!(1));
    assert_eq!(r.leave[0].unpaid, dec!(2));
    assert_eq!(r.leave[0].closing_balance, dec!(0));
    assert_eq!(r.warnings.len(), 1);
}

// Leave within balance does not touch pay.
#[test]
fn paid_leave_does_not_reduce_pay() {
    let mut i = input(vec![employment(ACADEMY, &[("BASIC", dec!(90000))])]);
    i.leave_taken = vec![LeaveTaken {
        leave_type: "annual".into(),
        days: dec!(2),
    }];
    i.leave_balances = vec![LeaveBalance {
        leave_type: "annual".into(),
        available: dec!(14),
    }];
    let r = run(&i);
    let u = r.unit(ACADEMY).unwrap();
    assert_eq!(deduction(u, "NOPAY"), None);
    assert_eq!(u.net_pay, dec!(90000) - dec!(7200));
    assert_eq!(r.leave[0].closing_balance, dec!(12));
}

// Basic 72,000, divisor 30, 8-hour day: hourly 300, per minute 5.
// Late 45 minutes: 225. OT 10 hours at 1.5x: 10 x 300 x 1.5 = 4,500.
// Gross 76,500. EPF base 72,000 - 225 = 71,775: employee 5,742.
// APIT base 76,500 - 225 = 76,275: 0. Net 76,500 - 225 - 5,742 = 70,533.
#[test]
fn late_and_overtime() {
    let mut e = employment(SOFTWARE, &[("BASIC", dec!(72000))]);
    e.attendance.late_minutes = dec!(45);
    e.attendance.ot_hours = dec!(10);
    e.rules.late = LateRule::PerMinuteOfRateBase { hours_per_day: dec!(8) };
    e.rules.ot = OtRule::MultipleOfHourly {
        multiplier: dec!(1.5),
        hours_per_day: dec!(8),
    };
    let r = run(&input(vec![e]));
    let u = r.unit(SOFTWARE).unwrap();
    assert_eq!(u.earnings.iter().find(|l| l.code == "OT").unwrap().amount, dec!(4500));
    assert_eq!(deduction(u, "LATE"), Some(dec!(225)));
    assert_eq!(u.gross_earnings, dec!(76500));
    assert_eq!(u.epf_base, dec!(71775));
    assert_eq!(u.epf_employee, dec!(5742));
    assert_eq!(u.net_pay, dec!(70533));
}

// Basic 80,000; loan balance 12,000 at 5,000 a month; advance 10,000.
// EPF 6,400. Net 80,000 - 6,400 - 5,000 - 10,000 = 58,600. Loan closes at 7,000.
#[test]
fn loan_instalment_and_advance_recovery() {
    let mut i = input(vec![employment(ACADEMY, &[("BASIC", dec!(80000))])]);
    i.loans = vec![Loan {
        id: "L1".into(),
        unit: ACADEMY.into(),
        balance: dec!(12000),
        instalment: dec!(5000),
        settle_in_full: false,
    }];
    i.advances = vec![Advance {
        id: "A1".into(),
        unit: ACADEMY.into(),
        outstanding: dec!(10000),
    }];
    let r = run(&i);
    let u = r.unit(ACADEMY).unwrap();
    assert_eq!(deduction(u, "LOAN:L1"), Some(dec!(5000)));
    assert_eq!(deduction(u, "ADVANCE:A1"), Some(dec!(10000)));
    assert_eq!(u.net_pay, dec!(58600));
    let loan = r.loan_recoveries.iter().find(|l| l.id == "L1").unwrap();
    assert_eq!(loan.closing_balance, dec!(7000));
}

// A person paid by both units (the CEO case, open decision 2).
// Academy basic 200,000, Software basic 150,000; combined 350,000.
// EPF employee 28,000 split 16,000 / 12,000; employer 42,000 split 24,000 / 18,000;
// ETF 10,500 split 6,000 / 4,500.
// APIT on combined 350,000 (30% band): 350,000 x 30% - 72,500 = 32,500,
// split 200/350 and 150/350: 18,571.43 / 13,928.57.
// Net: Academy 200,000 - 16,000 - 18,571.43 = 165,428.57;
//      Software 150,000 - 12,000 - 13,928.57 = 124,071.43; total 289,500.
#[test]
fn staff_paid_by_both_units_combined() {
    let r = run(&input(vec![
        employment(ACADEMY, &[("BASIC", dec!(200000))]),
        employment(SOFTWARE, &[("BASIC", dec!(150000))]),
    ]));
    let a = r.unit(ACADEMY).unwrap();
    let s = r.unit(SOFTWARE).unwrap();
    assert_eq!((a.epf_employee, s.epf_employee), (dec!(16000), dec!(12000)));
    assert_eq!((a.epf_employer, s.epf_employer), (dec!(24000), dec!(18000)));
    assert_eq!((a.etf, s.etf), (dec!(6000), dec!(4500)));
    assert_eq!(r.totals.apit, dec!(32500));
    assert_eq!((a.apit, s.apit), (dec!(18571.43), dec!(13928.57)));
    assert_eq!((a.net_pay, s.net_pay), (dec!(165428.57), dec!(124071.43)));
    assert_eq!(r.totals.net_pay, dec!(289500));
}

// Same person under the per-unit alternative: Academy 200,000 x 6% - 9,000 = 3,000;
// Software 150,000 is within relief: 0. Total APIT 3,000 instead of 32,500,
// which is why open decision 2 matters.
#[test]
fn staff_paid_by_both_units_per_unit_alternative() {
    let i = input(vec![
        employment(ACADEMY, &[("BASIC", dec!(200000))]),
        employment(SOFTWARE, &[("BASIC", dec!(150000))]),
    ]);
    let r = calculate(&i, &catalogue(), &RateBook::sri_lanka(), MultiUnitPolicy::PerUnit).unwrap();
    assert_eq!(r.unit(ACADEMY).unwrap().apit, dec!(3000));
    assert_eq!(r.unit(SOFTWARE).unwrap().apit, dec!(0));
    assert_eq!(r.totals.apit, dec!(3000));
}

// Other deductions reduce net pay but not the EPF or APIT bases.
#[test]
fn other_deduction() {
    let r = run(&input(vec![employment(
        ACADEMY,
        &[("BASIC", dec!(50000)), ("WELFARE", dec!(500))],
    )]));
    let u = r.unit(ACADEMY).unwrap();
    assert_eq!(u.epf_base, dec!(50000));
    assert_eq!(u.net_pay, dec!(50000) - dec!(4000) - dec!(500));
}

#[test]
fn negative_net_pay_is_flagged_not_hidden() {
    let mut i = input(vec![employment(ACADEMY, &[("BASIC", dec!(30000))])]);
    i.advances = vec![Advance {
        id: "A1".into(),
        unit: ACADEMY.into(),
        outstanding: dec!(40000),
    }];
    let r = run(&i);
    assert_eq!(r.unit(ACADEMY).unwrap().net_pay, dec!(30000) - dec!(2400) - dec!(40000));
    assert!(r.warnings.iter().any(|w| w.contains("net pay is negative")));
}

#[test]
fn bonus_warns_about_lump_sum_table() {
    let r = run(&input(vec![employment(
        ACADEMY,
        &[("BASIC", dec!(100000)), ("BONUS", dec!(100000))],
    )]));
    assert!(r.warnings.iter().any(|w| w.contains("non-regular")));
}

// 55,555.55 x 8% = 4,444.444: 4,444.44 in cents, 4,444 in whole rupees.
#[test]
fn rounding_mode_comes_from_the_rate_book() {
    let i = input(vec![employment(ACADEMY, &[("BASIC", dec!(55555.55))])]);
    let r = run(&i);
    assert_eq!(r.totals.epf_employee, dec!(4444.44));
    let mut rates = StatutoryRates::sri_lanka_2025_04();
    rates.rounding = Rounding::Rupee;
    let r = calculate(
        &i,
        &catalogue(),
        &RateBook::new(vec![rates]),
        MultiUnitPolicy::default(),
    )
    .unwrap();
    assert_eq!(r.totals.epf_employee, dec!(4444));
}

#[test]
fn unknown_component_is_an_error() {
    let i = input(vec![employment(ACADEMY, &[("MYSTERY", dec!(1000))])]);
    let err = calculate(&i, &catalogue(), &RateBook::sri_lanka(), MultiUnitPolicy::default()).unwrap_err();
    assert_eq!(err, PayrollError::UnknownComponent("MYSTERY".into()));
}

#[test]
fn loan_from_a_unit_without_employment_is_an_error() {
    let mut i = input(vec![employment(ACADEMY, &[("BASIC", dec!(80000))])]);
    i.loans = vec![Loan {
        id: "L1".into(),
        unit: SOFTWARE.into(),
        balance: dec!(1000),
        instalment: dec!(500),
        settle_in_full: false,
    }];
    assert!(matches!(
        calculate(&i, &catalogue(), &RateBook::sri_lanka(), MultiUnitPolicy::default()),
        Err(PayrollError::InvalidInput(_))
    ));
}

#[test]
fn variance_flags_outliers_against_last_month() {
    let oct = run(&input(vec![employment(ACADEMY, &[("BASIC", dec!(100000))])]));
    let nov = run(&input(vec![employment(
        ACADEMY,
        &[("BASIC", dec!(100000)), ("OT", dec!(15000))],
    )]));
    let v = compare(&oct, &nov, dec!(10));
    let gross = v.iter().find(|x| x.field == "gross_earnings").unwrap();
    assert_eq!(gross.change, dec!(15000));
    assert!(gross.outlier);
    let epf = v.iter().find(|x| x.field == "epf_employee").unwrap();
    assert!(!epf.outlier);
}

#[test]
fn starter_catalogue_runs() {
    let i = input(vec![employment(
        ACADEMY,
        &[("BASIC", dec!(100000)), ("TRAVEL", dec!(10000))],
    )]);
    let r = calculate(
        &i,
        &Catalogue::marazin_starter(),
        &RateBook::sri_lanka(),
        MultiUnitPolicy::default(),
    )
    .unwrap();
    assert_eq!(r.totals.net_pay, dec!(102000));
}
