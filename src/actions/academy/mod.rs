//! The Academy module (spec section 5): fees, collections, refunds, mentor payouts and commission.

pub mod approvals;
pub mod cash;
pub mod collections;
pub mod commissions;
pub mod discounts;
pub mod enrolments;
pub mod installments;
pub mod ledger;
pub mod mentor_payouts;
pub mod numbering;
pub mod payments;
pub mod refunds;
pub mod reminders;
pub mod revenue;
pub mod transfers;

use laravel::time::civil::Date;

use crate::config::academy::Academy;
use crate::models::BusinessUnit;

/// The Academy's business unit.
pub async fn unit() -> laravel::Result<BusinessUnit> {
    BusinessUnit::query()
        .filter(BusinessUnit::code.eq(Academy::current().unit_code))
        .first_or_fail()
        .await
}

/// Formats cents as rupees for messages, like `LKR 20,000.00`.
pub fn lkr(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let cents = cents.unsigned_abs();
    let rupees = (cents / 100).to_string();

    let mut grouped = String::new();
    for (index, digit) in rupees.chars().enumerate() {
        if index > 0 && (rupees.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }

    format!("{sign}LKR {grouped}.{:02}", cents % 100)
}

/// Whole calendar months from `start`'s month through `through`'s month, inclusive.
pub fn months_through(start: Date, through: Date) -> i32 {
    let months = (i32::from(through.year()) - i32::from(start.year())) * 12 + i32::from(through.month())
        - i32::from(start.month())
        + 1;

    months.max(0)
}

/// `amount × numerator / denominator`, rounded down, without overflowing on large amounts.
pub fn share(amount: i64, numerator: i64, denominator: i64) -> i64 {
    if denominator == 0 {
        return 0;
    }

    (i128::from(amount) * i128::from(numerator) / i128::from(denominator)) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rupees_are_grouped_in_thousands() {
        assert_eq!(lkr(2_000_000), "LKR 20,000.00");
        assert_eq!(lkr(50), "LKR 0.50");
        assert_eq!(lkr(-123_456_789), "-LKR 1,234,567.89");
    }

    #[test]
    fn months_count_both_ends() {
        let start: Date = "2027-01-15".parse().unwrap();

        assert_eq!(months_through(start, "2026-12-31".parse().unwrap()), 0);
        assert_eq!(months_through(start, "2027-01-01".parse().unwrap()), 1);
        assert_eq!(months_through(start, "2027-06-30".parse().unwrap()), 6);
    }
}
