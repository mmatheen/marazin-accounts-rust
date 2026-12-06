use laravel::config::Section;

/// Payroll settings that wait on open decisions in spec section 9, kept here so each answer is a setting, not a code change.
#[derive(Debug, Clone, Section)]
pub struct Payroll {
    /// The legal employer name printed on payslips and returns.
    #[env("PAYROLL_COMPANY_NAME", default = "Marazin (Pvt) Ltd")]
    pub company_name: String,

    /// Decision 2 (agreed 2026-12-06): `combined` works out EPF and APIT on a person's pay from both units, then splits it; `per_unit` treats each unit alone.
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

    /// GUESS(decision 5 caps): a staff loan is at most this many months of basic salary.
    #[env("PAYROLL_LOAN_MAX_BASIC_MULTIPLE", default = 3)]
    pub loan_max_basic_multiple: u32,

    /// GUESS(decision 5 caps): a staff loan is repaid within this many monthly instalments.
    #[env("PAYROLL_LOAN_MAX_INSTALMENTS", default = 12)]
    pub loan_max_instalments: u32,

    /// Decision 6: completed years of service before gratuity is due at exit (Payment of Gratuity Act: five).
    #[env("PAYROLL_GRATUITY_MIN_YEARS", default = 5)]
    pub gratuity_min_years: u32,
}

impl Payroll {
    pub fn current() -> Payroll {
        laravel::config().section::<Payroll>().clone()
    }
}
