use std::collections::BTreeMap;

use crate::error::PayrollError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComponentKind {
    Earning,
    Deduction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variability {
    /// Same every month unless the salary is changed (e.g. basic).
    Fixed,
    /// Entered or computed each month (e.g. OT, commission).
    Variable,
}

/// A configurable salary component with the flags from spec 4.2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentDef {
    pub code: String,
    pub name: String,
    pub kind: ComponentKind,
    /// Counts toward EPF/ETF "earnings" (employee 8%, employer 12% and ETF 3%).
    pub epf_etf_liable: bool,
    /// Counts toward APIT taxable income.
    pub apit_taxable: bool,
    pub variability: Variability,
    /// Reduced pro rata for no-pay days.
    pub prorated_by_attendance: bool,
    /// Part of the base used to work out daily, hourly and per-minute rates
    /// for no-pay divisors, late deductions and OT (normally basic only).
    pub in_rate_base: bool,
    /// A regular monthly payment. Non-regular payments (bonus, arrears) are
    /// taxed under a different APIT table, which this version does not have
    /// yet; the engine warns when one appears.
    pub regular: bool,
}

impl ComponentDef {
    pub fn earning(code: &str, name: &str) -> Self {
        Self {
            code: code.into(),
            name: name.into(),
            kind: ComponentKind::Earning,
            epf_etf_liable: false,
            apit_taxable: true,
            variability: Variability::Fixed,
            prorated_by_attendance: false,
            in_rate_base: false,
            regular: true,
        }
    }

    pub fn deduction(code: &str, name: &str) -> Self {
        Self {
            code: code.into(),
            name: name.into(),
            kind: ComponentKind::Deduction,
            epf_etf_liable: false,
            apit_taxable: false,
            variability: Variability::Variable,
            prorated_by_attendance: false,
            in_rate_base: false,
            regular: true,
        }
    }

    pub fn epf(mut self, v: bool) -> Self {
        self.epf_etf_liable = v;
        self
    }
    pub fn apit(mut self, v: bool) -> Self {
        self.apit_taxable = v;
        self
    }
    pub fn variable(mut self) -> Self {
        self.variability = Variability::Variable;
        self
    }
    pub fn prorated(mut self, v: bool) -> Self {
        self.prorated_by_attendance = v;
        self
    }
    pub fn rate_base(mut self, v: bool) -> Self {
        self.in_rate_base = v;
        self
    }
    pub fn non_regular(mut self) -> Self {
        self.regular = false;
        self
    }
}

/// The set of components a company has configured, keyed by code.
#[derive(Debug, Clone, Default)]
pub struct Catalogue {
    by_code: BTreeMap<String, ComponentDef>,
}

impl Catalogue {
    pub fn new(defs: impl IntoIterator<Item = ComponentDef>) -> Self {
        Self {
            by_code: defs.into_iter().map(|d| (d.code.clone(), d)).collect(),
        }
    }

    pub fn insert(&mut self, def: ComponentDef) {
        self.by_code.insert(def.code.clone(), def);
    }

    pub fn get(&self, code: &str) -> Result<&ComponentDef, PayrollError> {
        self.by_code
            .get(code)
            .ok_or_else(|| PayrollError::UnknownComponent(code.into()))
    }

    /// Engine-generated codes that must exist in the catalogue.
    pub const OT: &'static str = "OT";

    /// A starter catalogue for Marazin. Every flag below is a placeholder.
    ///
    /// GUESS(input 9): the Head of Finance has not yet confirmed, per
    /// allowance, whether it is EPF/ETF liable and APIT taxable. The flags
    /// follow common Sri Lankan practice (overtime and bonus outside EPF
    /// earnings; nearly all cash pay APIT taxable) and must be reviewed.
    ///
    /// GUESS(open decision 3): staff mentor payouts are modelled as a payroll
    /// earning (`MENTOR`), APIT taxable, not EPF liable, until decided.
    pub fn marazin_starter() -> Self {
        Self::new([
            ComponentDef::earning("BASIC", "Basic salary")
                .epf(true)
                .prorated(true)
                .rate_base(true),
            ComponentDef::earning("ALLOW", "Fixed allowance")
                .epf(false)
                .prorated(true),
            ComponentDef::earning("TRAVEL", "Travelling allowance").epf(false),
            ComponentDef::earning(Self::OT, "Overtime").epf(false).variable(),
            ComponentDef::earning("COMMISSION", "Commission").epf(true).variable(),
            ComponentDef::earning("INCENTIVE", "Incentive").epf(false).variable(),
            ComponentDef::earning("MENTOR", "Staff mentor payout")
                .epf(false)
                .variable(),
            ComponentDef::earning("ARREARS", "Salary arrears")
                .epf(true)
                .variable()
                .non_regular(),
            ComponentDef::earning("BONUS", "Bonus")
                .epf(false)
                .variable()
                .non_regular(),
            ComponentDef::deduction("OTHER_DED", "Other deduction"),
        ])
    }
}
