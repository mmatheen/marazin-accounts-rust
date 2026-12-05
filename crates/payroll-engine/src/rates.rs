use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use crate::error::PayrollError;
use crate::money::Rounding;
use crate::period::PayPeriod;

/// One band of the annual personal income tax table. `up_to` is the upper
/// bound of annual taxable income for this band (cumulative, not the band's
/// width); `None` means the band has no upper bound.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApitBand {
    pub up_to: Option<Decimal>,
    pub rate: Decimal,
}

/// Statutory rates in force from `effective_from` until the next entry in the
/// rate book. A budget change is a new entry here, not a code change (spec 4.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatutoryRates {
    pub effective_from: PayPeriod,
    pub label: String,
    pub epf_employee: Decimal,
    pub epf_employer: Decimal,
    pub etf_employer: Decimal,
    /// Annual tax bands, ascending. Monthly APIT is worked out by annualising
    /// the month's taxable pay, which reproduces the IRD's monthly table
    /// formulas exactly (e.g. taxable x 18% - 37,000) with no edge rounding.
    pub apit_annual: Vec<ApitBand>,
    pub rounding: Rounding,
}

impl StatutoryRates {
    /// Rates in force from 1 April 2025 (Y/A 2025/26), unchanged for 2026/27:
    /// EPF 8% employee, 12% employer, ETF 3%, APIT relief LKR 1,800,000 a
    /// year (150,000 a month), then 6% on the next 1,000,000, 18%, 24% and
    /// 30% on the next 500,000 each, and 36% on the balance.
    ///
    /// Checked on 2026-12-05 against published 2026/27 APIT guides. Budget
    /// 2027 proposals for April 2027 are not law yet and are not included.
    pub fn sri_lanka_2025_04() -> Self {
        Self {
            effective_from: PayPeriod::new(2025, 4),
            label: "Sri Lanka from April 2025 (Y/A 2025/26, 2026/27)".into(),
            epf_employee: dec!(0.08),
            epf_employer: dec!(0.12),
            etf_employer: dec!(0.03),
            apit_annual: vec![
                ApitBand {
                    up_to: Some(dec!(1800000)),
                    rate: dec!(0),
                },
                ApitBand {
                    up_to: Some(dec!(2800000)),
                    rate: dec!(0.06),
                },
                ApitBand {
                    up_to: Some(dec!(3300000)),
                    rate: dec!(0.18),
                },
                ApitBand {
                    up_to: Some(dec!(3800000)),
                    rate: dec!(0.24),
                },
                ApitBand {
                    up_to: Some(dec!(4300000)),
                    rate: dec!(0.30),
                },
                ApitBand {
                    up_to: None,
                    rate: dec!(0.36),
                },
            ],
            rounding: Rounding::Cents,
        }
    }

    /// Monthly APIT on regular monthly taxable income, before rounding:
    /// annual tax on 12 x the month's pay, divided by 12.
    pub fn apit_on_monthly(&self, taxable: Decimal) -> Decimal {
        self.annual_tax(taxable * Decimal::from(12)) / Decimal::from(12)
    }

    /// Annual tax on annual taxable income.
    pub fn annual_tax(&self, taxable: Decimal) -> Decimal {
        let mut tax = Decimal::ZERO;
        let mut lower = Decimal::ZERO;
        for band in &self.apit_annual {
            if taxable <= lower {
                break;
            }
            let upper = band.up_to.map_or(taxable, |u| u.min(taxable));
            tax += (upper - lower) * band.rate;
            match band.up_to {
                Some(u) => lower = u,
                None => break,
            }
        }
        tax
    }
}

/// Effective-dated statutory rates.
#[derive(Debug, Clone, Default)]
pub struct RateBook {
    entries: Vec<StatutoryRates>,
}

impl RateBook {
    pub fn new(mut entries: Vec<StatutoryRates>) -> Self {
        entries.sort_by_key(|e| e.effective_from);
        Self { entries }
    }

    /// The default book for Marazin today.
    pub fn sri_lanka() -> Self {
        Self::new(vec![StatutoryRates::sri_lanka_2025_04()])
    }

    pub fn add(&mut self, rates: StatutoryRates) {
        self.entries.push(rates);
        self.entries.sort_by_key(|e| e.effective_from);
    }

    /// The latest entry effective on or before `period`.
    pub fn for_period(&self, period: PayPeriod) -> Result<&StatutoryRates, PayrollError> {
        self.entries
            .iter()
            .rev()
            .find(|e| e.effective_from <= period)
            .ok_or(PayrollError::NoRatesForPeriod(period))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::money::cents;

    fn apit(x: Decimal) -> Decimal {
        StatutoryRates::sri_lanka_2025_04().apit_on_monthly(x)
    }

    #[test]
    fn apit_below_relief_is_zero() {
        assert_eq!(apit(dec!(0)), dec!(0));
        assert_eq!(apit(dec!(150000)), dec!(0));
    }

    #[test]
    fn apit_matches_published_monthly_formulas() {
        // Published monthly shortcut per band: taxable x rate - constant.
        assert_eq!(apit(dec!(200000)), dec!(200000) * dec!(0.06) - dec!(9000));
        assert_eq!(apit(dec!(250000)), dec!(250000) * dec!(0.18) - dec!(37000));
        assert_eq!(apit(dec!(300000)), dec!(300000) * dec!(0.24) - dec!(53500));
        assert_eq!(apit(dec!(340000)), dec!(340000) * dec!(0.30) - dec!(72500));
        assert_eq!(apit(dec!(500000)), dec!(500000) * dec!(0.36) - dec!(94000));
    }

    #[test]
    fn apit_is_continuous_at_band_edges() {
        // Tax at the top of each band: 5,000 / 12,500 / 22,500 / 35,000.
        assert_eq!(cents(apit(dec!(275000))), dec!(12500));
        assert_eq!(cents(apit(dec!(233333.33))), dec!(5000.00));
        assert_eq!(cents(apit(dec!(358333.33))), dec!(35000.00));
    }

    #[test]
    fn rate_book_picks_latest_effective_entry() {
        let mut book = RateBook::sri_lanka();
        let mut budget = StatutoryRates::sri_lanka_2025_04();
        budget.effective_from = PayPeriod::new(2027, 4);
        budget.apit_annual[0].up_to = Some(dec!(1950000));
        book.add(budget);
        let mar = book.for_period(PayPeriod::new(2027, 3)).unwrap();
        let apr = book.for_period(PayPeriod::new(2027, 4)).unwrap();
        assert_eq!(mar.apit_annual[0].up_to, Some(dec!(1800000)));
        assert_eq!(apr.apit_annual[0].up_to, Some(dec!(1950000)));
        assert!(book.for_period(PayPeriod::new(2025, 3)).is_err());
    }
}
