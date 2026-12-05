use laravel::config::Section;

/// Academy settings. Limits are guesses until the approvers and limits (spec input 16) are named.
#[derive(Debug, Clone, Section)]
pub struct Academy {
    /// Code of the Academy's business unit, also the prefix of its number series (MA-INV-0001).
    #[env("ACADEMY_UNIT_CODE", default = "MA")]
    pub unit_code: String,

    /// Discounts up to this amount apply without approval (LKR 5,000).
    #[env("ACADEMY_DISCOUNT_APPROVAL_LIMIT_CENTS", default = 500000)]
    pub discount_approval_limit_cents: i64,

    /// Refunds above this amount need a second approval level (LKR 25,000).
    #[env("ACADEMY_REFUND_SECOND_LEVEL_CENTS", default = 2500000)]
    pub refund_second_level_cents: i64,

    /// How many days before an instalment falls due the SMS reminder goes out.
    #[env("ACADEMY_REMINDER_DAYS", default = 3)]
    pub reminder_days: i64,

    #[env("PAYHERE_MERCHANT_ID")]
    pub payhere_merchant_id: Option<String>,

    #[env("PAYHERE_MERCHANT_SECRET")]
    pub payhere_merchant_secret: Option<String>,
}

impl Academy {
    pub fn current() -> Self {
        laravel::config().section::<Academy>().clone()
    }
}
