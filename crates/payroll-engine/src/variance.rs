use rust_decimal::Decimal;

use crate::calc::EmployeePayResult;

/// Change in one figure against last month, for the draft run review (spec 4.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variance {
    pub field: &'static str,
    pub previous: Decimal,
    pub current: Decimal,
    pub change: Decimal,
    /// True when the change is at least `threshold_pct` of last month's figure,
    /// or last month was zero and this month is not.
    pub outlier: bool,
}

/// Compare this month's totals with last month's for one employee.
/// `threshold_pct` is a percentage, e.g. 10 for 10%.
pub fn compare(previous: &EmployeePayResult, current: &EmployeePayResult, threshold_pct: Decimal) -> Vec<Variance> {
    let p = &previous.totals;
    let c = &current.totals;
    [
        ("gross_earnings", p.gross_earnings, c.gross_earnings),
        ("epf_employee", p.epf_employee, c.epf_employee),
        ("apit", p.apit, c.apit),
        ("total_deductions", p.total_deductions, c.total_deductions),
        ("net_pay", p.net_pay, c.net_pay),
        ("employer_cost", p.employer_cost, c.employer_cost),
    ]
    .into_iter()
    .map(|(field, previous, current)| {
        let change = current - previous;
        let outlier = if previous.is_zero() {
            !current.is_zero()
        } else {
            (change.abs() * Decimal::from(100) / previous.abs()) >= threshold_pct
        };
        Variance {
            field,
            previous,
            current,
            change,
            outlier,
        }
    })
    .collect()
}
