use laravel::config::Section;

/// Payroll settings that wait on open decisions in spec section 9, kept here so each answer is a setting, not a code change.
#[derive(Debug, Clone, Section)]
pub struct Payroll {
    /// The legal employer name printed on payslips and returns.
    #[env("PAYROLL_COMPANY_NAME", default = "Marazin (Pvt) Ltd")]
    pub company_name: String,

    /// GUESS(open decision 2): `combined` works out EPF and APIT on a person's pay from both units, then splits it; `per_unit` treats each unit alone.
    #[env("PAYROLL_MULTI_UNIT_POLICY", default = "combined")]
    pub multi_unit_policy: String,

    /// Change against last month, in percent, at which a draft payslip figure is flagged.
    #[env("PAYROLL_VARIANCE_THRESHOLD", default = 10)]
    pub variance_threshold: u32,

    /// GUESS: the unit whose runs pay the Academy's staff-mentor payouts.
    #[env("PAYROLL_MENTOR_PAYOUT_UNIT", default = "MA")]
    pub mentor_payout_unit: String,

    /// GUESS(input 14): EPF and ETF employer registration numbers for the returns.
    #[env("PAYROLL_EPF_EMPLOYER_NO", default = "")]
    pub epf_employer_no: String,

    #[env("PAYROLL_ETF_EMPLOYER_NO", default = "")]
    pub etf_employer_no: String,
}

impl Payroll {
    pub fn current() -> Payroll {
        laravel::config().section::<Payroll>().clone()
    }
}
