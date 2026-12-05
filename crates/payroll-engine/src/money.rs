use rust_decimal::{Decimal, RoundingStrategy};

/// How statutory amounts (EPF, ETF, APIT) are rounded.
///
/// GUESS(input 8): the current salary sheet has not been seen yet, so we do
/// not know whether it rounds statutory amounts to cents or whole rupees.
/// Cents is the default; switch the rate book to `Rupee` if the sheet does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rounding {
    Cents,
    Rupee,
}

impl Rounding {
    pub fn apply(self, amount: Decimal) -> Decimal {
        let dp = match self {
            Rounding::Cents => 2,
            Rounding::Rupee => 0,
        };
        amount
            .round_dp_with_strategy(dp, RoundingStrategy::MidpointAwayFromZero)
            .round_dp(2)
    }
}

/// Round an ordinary money amount to cents, half away from zero.
pub fn cents(amount: Decimal) -> Decimal {
    amount.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

/// Split `total` across `weights` in proportion, so the parts add up exactly to
/// `total` after rounding with `rounding`. Any rounding residual goes to the
/// part with the largest weight. If every weight is zero, the first part takes
/// the whole amount.
pub fn allocate(total: Decimal, weights: &[Decimal], rounding: Rounding) -> Vec<Decimal> {
    if weights.is_empty() {
        return Vec::new();
    }
    let sum: Decimal = weights.iter().copied().sum();
    let mut parts: Vec<Decimal> = if sum.is_zero() {
        let mut v = vec![Decimal::ZERO; weights.len()];
        v[0] = total;
        return v;
    } else {
        weights.iter().map(|w| rounding.apply(total * *w / sum)).collect()
    };
    let residual = total - parts.iter().copied().sum::<Decimal>();
    if !residual.is_zero() {
        let (idx, _) = weights
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(&a.0)))
            .expect("non-empty");
        parts[idx] += residual;
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn allocation_adds_up() {
        let parts = allocate(dec!(32500), &[dec!(200000), dec!(150000)], Rounding::Cents);
        assert_eq!(parts, vec![dec!(18571.43), dec!(13928.57)]);
        let parts = allocate(dec!(100), &[dec!(1), dec!(1), dec!(1)], Rounding::Cents);
        assert_eq!(parts.iter().copied().sum::<Decimal>(), dec!(100));
        assert_eq!(parts, vec![dec!(33.34), dec!(33.33), dec!(33.33)]);
    }

    #[test]
    fn allocation_with_zero_weights() {
        assert_eq!(
            allocate(dec!(10), &[dec!(0), dec!(0)], Rounding::Cents),
            vec![dec!(10), dec!(0)]
        );
    }

    #[test]
    fn rupee_rounding() {
        assert_eq!(Rounding::Rupee.apply(dec!(4480.50)), dec!(4481));
        assert_eq!(Rounding::Cents.apply(dec!(18571.425)), dec!(18571.43));
    }
}
