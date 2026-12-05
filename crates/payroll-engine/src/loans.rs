use rust_decimal::Decimal;

/// A staff loan with an instalment schedule (spec 4.4). Only approved, paid
/// out loans reach the engine.
///
/// GUESS(open decision 5): loans are interest free. If interest is decided,
/// it belongs in the loan schedule upstream; the engine only recovers the
/// instalment it is given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loan {
    pub id: String,
    /// The business unit whose payroll recovers the loan.
    pub unit: String,
    /// Balance outstanding before this run.
    pub balance: Decimal,
    pub instalment: Decimal,
    /// Recover the whole balance this run (early settlement or final settlement).
    pub settle_in_full: bool,
}

/// A salary advance, recovered in full from the next run (spec 4.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Advance {
    pub id: String,
    pub unit: String,
    pub outstanding: Decimal,
}

/// What a run recovers against one loan or advance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoanRecovery {
    pub id: String,
    pub unit: String,
    pub is_advance: bool,
    pub recovered: Decimal,
    pub closing_balance: Decimal,
}

impl Loan {
    pub fn recovery(&self) -> LoanRecovery {
        let due = if self.settle_in_full {
            self.balance
        } else {
            self.instalment.min(self.balance)
        };
        LoanRecovery {
            id: self.id.clone(),
            unit: self.unit.clone(),
            is_advance: false,
            recovered: due,
            closing_balance: self.balance - due,
        }
    }
}

impl Advance {
    pub fn recovery(&self) -> LoanRecovery {
        LoanRecovery {
            id: self.id.clone(),
            unit: self.unit.clone(),
            is_advance: true,
            recovered: self.outstanding,
            closing_balance: Decimal::ZERO,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn loan(balance: Decimal, settle: bool) -> Loan {
        Loan {
            id: "L1".into(),
            unit: "ACADEMY".into(),
            balance,
            instalment: dec!(5000),
            settle_in_full: settle,
        }
    }

    #[test]
    fn last_instalment_is_capped_at_balance() {
        let r = loan(dec!(3000), false).recovery();
        assert_eq!(r.recovered, dec!(3000));
        assert_eq!(r.closing_balance, dec!(0));
    }

    #[test]
    fn early_settlement_recovers_everything() {
        let r = loan(dec!(42000), true).recovery();
        assert_eq!(r.recovered, dec!(42000));
        assert_eq!(r.closing_balance, dec!(0));
    }
}
