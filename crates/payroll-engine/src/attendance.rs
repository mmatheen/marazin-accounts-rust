use rust_decimal::Decimal;

/// What the attendance module (fingerprint import, manual entries, approved
/// exceptions) hands the engine for one employment record and one month.
/// Daily grace minutes and half-day thresholds are applied upstream; the
/// engine receives chargeable totals.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AttendanceSummary {
    /// Days absent without approved leave (half days as 0.5).
    pub absent_days: Decimal,
    /// Days of approved unpaid (no-pay) leave.
    pub unpaid_leave_days: Decimal,
    /// Late minutes after grace, for the month.
    pub late_minutes: Decimal,
    /// Approved overtime hours, for employees eligible for OT.
    pub ot_hours: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaveTaken {
    pub leave_type: String,
    pub days: Decimal,
}

/// Leave available before this month's leave is taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaveBalance {
    pub leave_type: String,
    pub available: Decimal,
}

/// How this month's leave was treated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaveUsage {
    pub leave_type: String,
    pub taken: Decimal,
    pub paid: Decimal,
    /// Days over the balance, charged as no-pay.
    pub unpaid: Decimal,
    pub closing_balance: Decimal,
}

/// The day count a monthly salary is divided by to get a day's pay.
///
/// GUESS(input 11): Marazin's no-pay rule is not known yet. Common Sri Lankan
/// practice divides by 30 (or by the month's working days); both are offered
/// and the per-employee rule decides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoPayDivisor {
    /// A fixed divisor such as 30.
    Fixed(Decimal),
    /// The number of working days in this month, from the shift and holiday calendar.
    WorkingDays(Decimal),
}

impl NoPayDivisor {
    pub fn days(self) -> Decimal {
        match self {
            NoPayDivisor::Fixed(d) | NoPayDivisor::WorkingDays(d) => d,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LateRule {
    None,
    /// Deduct each late minute at the per-minute rate of the rate base:
    /// rate base / divisor / hours per day / 60.
    PerMinuteOfRateBase {
        hours_per_day: Decimal,
    },
    /// Deduct a flat amount per late minute.
    FlatPerMinute(Decimal),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OtRule {
    NotEligible,
    /// OT hours x hourly rate x multiplier, where hourly rate =
    /// rate base / divisor / hours per day.
    ///
    /// GUESS(input 11): the usual Shop and Office rate is 1.5x the hourly
    /// rate of basic, but Marazin's OT rate per employee is not known yet.
    MultipleOfHourly {
        multiplier: Decimal,
        hours_per_day: Decimal,
    },
    /// OT hours x a fixed hourly amount.
    FixedHourly(Decimal),
}

/// Per-employee pay rules for attendance (spec 4.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttendanceRules {
    pub no_pay_divisor: NoPayDivisor,
    pub late: LateRule,
    pub ot: OtRule,
}

impl Default for AttendanceRules {
    fn default() -> Self {
        Self {
            no_pay_divisor: NoPayDivisor::Fixed(Decimal::from(30)),
            late: LateRule::None,
            ot: OtRule::NotEligible,
        }
    }
}

/// Apply leave taken against balances. Returns the usage per type and the
/// total days to charge as no-pay because the balance ran out.
///
/// GUESS(input 10): leave with no balance row is treated as having zero
/// balance (so it is all no-pay). Carry-forward is the leave module's job.
pub fn apply_leave(taken: &[LeaveTaken], balances: &[LeaveBalance]) -> (Vec<LeaveUsage>, Decimal) {
    let mut usage: Vec<LeaveUsage> = Vec::new();
    let mut unpaid_total = Decimal::ZERO;
    for t in taken {
        let already: Decimal = usage
            .iter()
            .filter(|u| u.leave_type == t.leave_type)
            .map(|u| u.paid)
            .sum();
        let opening = balances
            .iter()
            .find(|b| b.leave_type == t.leave_type)
            .map_or(Decimal::ZERO, |b| b.available);
        let available = (opening - already).max(Decimal::ZERO);
        let paid = t.days.min(available);
        let unpaid = t.days - paid;
        unpaid_total += unpaid;
        usage.push(LeaveUsage {
            leave_type: t.leave_type.clone(),
            taken: t.days,
            paid,
            unpaid,
            closing_balance: available - paid,
        });
    }
    (usage, unpaid_total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn leave_over_balance_becomes_no_pay() {
        let taken = vec![
            LeaveTaken {
                leave_type: "casual".into(),
                days: dec!(3),
            },
            LeaveTaken {
                leave_type: "medical".into(),
                days: dec!(1),
            },
        ];
        let balances = vec![LeaveBalance {
            leave_type: "casual".into(),
            available: dec!(2),
        }];
        let (usage, unpaid) = apply_leave(&taken, &balances);
        assert_eq!(unpaid, dec!(2));
        assert_eq!(usage[0].paid, dec!(2));
        assert_eq!(usage[0].unpaid, dec!(1));
        assert_eq!(usage[0].closing_balance, dec!(0));
        assert_eq!(usage[1].unpaid, dec!(1));
    }
}
