//! The APIT checker on the payroll settings screen: what one month's pay costs in APIT, EPF and ETF under the rates in
//! force, worked out by the same engine as a payroll run, so staff can check a figure without running payroll.

use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use payroll_engine as engine;
use serde::Serialize;

use super::runs::rate_set;
use crate::models::payroll::StatutoryRateSet;
use crate::support::payroll::money::{from_engine, to_engine};

#[derive(Debug, Serialize)]
pub struct Band {
    pub from: Decimal,
    pub to: Option<Decimal>,
    pub rate: Decimal,
    /// Annual taxable pay that falls in this band, and the tax on it.
    pub taxed: Decimal,
    pub tax: Decimal,
}

#[derive(Debug, Serialize)]
pub struct Check {
    pub rates: String,
    pub monthly_taxable: Decimal,
    pub annual_taxable: Decimal,
    pub annual_tax: Decimal,
    pub monthly_apit: Decimal,
    pub bands: Vec<Band>,
    pub epf_base: Decimal,
    pub epf_employee: Decimal,
    pub epf_employer: Decimal,
    pub etf: Decimal,
}

/// `None` when no rate set covers `period`.
pub async fn check(period: Date, monthly_taxable: &Decimal, epf_base: &Decimal) -> laravel::Result<Option<Check>> {
    let book = engine::RateBook::new(StatutoryRateSet::all().await?.iter().map(rate_set).collect());
    let Ok(rates) = book.for_period(engine::PayPeriod::new(i32::from(period.year()), period.month() as u32)) else {
        return Ok(None);
    };

    let monthly = to_engine(monthly_taxable);
    let annual = monthly * rust_decimal::Decimal::from(12);
    let mut bands = Vec::new();
    let mut lower = rust_decimal::Decimal::ZERO;
    for band in &rates.apit_annual {
        let upper = band.up_to.map_or(annual.max(lower), |u| u.min(annual).max(lower));
        let taxed = (upper - lower).max(rust_decimal::Decimal::ZERO);
        bands.push(Band {
            from: from_engine(lower),
            to: band.up_to.map(from_engine),
            rate: from_engine(band.rate),
            taxed: from_engine(taxed),
            tax: from_engine((taxed * band.rate).round_dp(2)),
        });
        match band.up_to {
            Some(u) => lower = u,
            None => break,
        }
    }

    let base = to_engine(epf_base);
    let cents = |value: rust_decimal::Decimal| from_engine(value.round_dp(2));
    Ok(Some(Check {
        rates: rates.label.clone(),
        monthly_taxable: monthly_taxable.clone(),
        annual_taxable: from_engine(annual),
        annual_tax: cents(rates.annual_tax(annual)),
        monthly_apit: cents(rates.apit_on_monthly(monthly)),
        bands,
        epf_base: epf_base.clone(),
        epf_employee: cents(base * rates.epf_employee),
        epf_employer: cents(base * rates.epf_employer),
        etf: cents(base * rates.etf_employer),
    }))
}
