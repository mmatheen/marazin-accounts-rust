//! Monthly investor profit-share arithmetic, kept free of the database so each
//! contract option can be checked on its own.

use laravel::numeric::Decimal;
use serde::{Deserialize, Serialize};

use laravel::prelude::*;

/// How a minimum monthly payout works. The final choice is a contract decision
/// for management (spec 7.1)...
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MinimumPayout {
    None,
    /// Shortfalls are paid as an advance and recovered from profit above the minimum.
    Advance,
    /// Shortfalls are paid and never recovered.
    Guaranteed,
}

#[derive(Clone, Debug)]
pub struct Terms {
    pub share_percent: Decimal,
    pub minimum: MinimumPayout,
    pub minimum_amount: Decimal,
    pub carries_losses_forward: bool,
}

/// What the previous month's statement left open.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Balances {
    pub loss_carried_forward: Decimal,
    pub advance_outstanding: Decimal,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Month {
    pub profit_base: Decimal,
    pub share_amount: Decimal,
    pub advance_recovered: Decimal,
    pub minimum_top_up: Decimal,
    pub payout_due: Decimal,
    pub closing: Balances,
}

pub fn calculate(terms: &Terms, scope_profit: &Decimal, opening: &Balances) -> Month {
    let zero = Decimal::default();

    let (profit_base, loss_carried_forward) = if terms.carries_losses_forward {
        let net = scope_profit - &opening.loss_carried_forward;
        if net < zero {
            (zero.clone(), -net)
        } else {
            (net, zero.clone())
        }
    } else {
        (scope_profit.clone().max(zero.clone()), zero.clone())
    };

    let share_amount = money(&profit_base * &terms.share_percent / Decimal::from(100));
    let minimum = match terms.minimum {
        MinimumPayout::None => zero.clone(),
        _ => terms.minimum_amount.clone(),
    };

    let mut advance_outstanding = opening.advance_outstanding.clone();
    let mut advance_recovered = zero.clone();
    let mut minimum_top_up = zero.clone();

    let payout_due = if share_amount >= minimum {
        if terms.minimum == MinimumPayout::Advance {
            advance_recovered = (&share_amount - &minimum).min(advance_outstanding.clone());
            advance_outstanding = &advance_outstanding - &advance_recovered;
        }
        &share_amount - &advance_recovered
    } else {
        minimum_top_up = &minimum - &share_amount;
        if terms.minimum == MinimumPayout::Advance {
            advance_outstanding = &advance_outstanding + &minimum_top_up;
        }
        minimum
    };

    Month {
        profit_base,
        share_amount,
        advance_recovered,
        minimum_top_up,
        payout_due,
        closing: Balances {
            loss_carried_forward,
            advance_outstanding,
        },
    }
}

/// Rounds to cents. `Decimal::round` rounds half to even, which is what we want for
/// repeated monthly rounding; change here if the contracts say otherwise...
fn money(amount: Decimal) -> Decimal {
    amount.round(2).with_scale(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(value: &str) -> Decimal {
        value.parse().unwrap()
    }

    fn terms(minimum: MinimumPayout, carries_losses_forward: bool) -> Terms {
        Terms {
            share_percent: d("20"),
            minimum,
            minimum_amount: d("50000"),
            carries_losses_forward,
        }
    }

    #[test]
    fn a_plain_share_of_profit() {
        let month = calculate(&terms(MinimumPayout::None, true), &d("1000000"), &Balances::default());

        assert_eq!(month.share_amount, d("200000"));
        assert_eq!(month.payout_due, d("200000"));
        assert_eq!(month.closing, Balances::default());
    }

    #[test]
    fn losses_carry_forward_against_later_profit() {
        let terms = terms(MinimumPayout::None, true);

        let loss = calculate(&terms, &d("-300000"), &Balances::default());
        assert_eq!(loss.payout_due, d("0"));
        assert_eq!(loss.closing.loss_carried_forward, d("300000"));

        let recovery = calculate(&terms, &d("500000"), &loss.closing);
        assert_eq!(recovery.profit_base, d("200000"));
        assert_eq!(recovery.payout_due, d("40000"));
        assert_eq!(recovery.closing.loss_carried_forward, d("0"));
    }

    #[test]
    fn losses_are_forgotten_when_the_agreement_says_so() {
        let terms = terms(MinimumPayout::None, false);

        let loss = calculate(&terms, &d("-300000"), &Balances::default());
        let next = calculate(&terms, &d("500000"), &loss.closing);

        assert_eq!(loss.closing.loss_carried_forward, d("0"));
        assert_eq!(next.payout_due, d("100000"));
    }

    #[test]
    fn a_guaranteed_minimum_is_topped_up_and_never_recovered() {
        let terms = terms(MinimumPayout::Guaranteed, true);

        let thin = calculate(&terms, &d("100000"), &Balances::default());
        assert_eq!(thin.minimum_top_up, d("30000"));
        assert_eq!(thin.payout_due, d("50000"));

        let strong = calculate(&terms, &d("1000000"), &thin.closing);
        assert_eq!(strong.advance_recovered, d("0"));
        assert_eq!(strong.payout_due, d("200000"));
    }

    #[test]
    fn an_advance_minimum_is_recovered_from_profit_above_the_minimum() {
        let terms = terms(MinimumPayout::Advance, true);

        let thin = calculate(&terms, &d("100000"), &Balances::default());
        assert_eq!(thin.payout_due, d("50000"));
        assert_eq!(thin.closing.advance_outstanding, d("30000"));

        let strong = calculate(&terms, &d("300000"), &thin.closing);
        assert_eq!(strong.share_amount, d("60000"));
        assert_eq!(strong.advance_recovered, d("10000"));
        assert_eq!(strong.payout_due, d("50000"));
        assert_eq!(strong.closing.advance_outstanding, d("20000"));
    }

    #[test]
    fn shares_are_rounded_to_cents() {
        let mut terms = terms(MinimumPayout::None, true);
        terms.share_percent = d("12.5");

        let month = calculate(&terms, &d("1000.03"), &Balances::default());

        assert_eq!(month.share_amount, d("125.00"));
    }
}
