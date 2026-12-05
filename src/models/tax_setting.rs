use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

/// The VAT/SSCL switch per unit (spec 6.4). Both are off until the business registers.
#[model]
pub struct TaxSetting {
    pub id: u64,
    pub business_unit_id: u64,
    #[default]
    pub vat_enabled: bool,
    pub vat_rate: Decimal,
    #[default]
    pub sscl_enabled: bool,
    pub sscl_rate: Decimal,
    pub vat_number: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl TaxSetting {
    pub fn is_on(&self) -> bool {
        self.vat_enabled || self.sscl_enabled
    }

    /// SSCL is charged on the net value and VAT on the net value plus SSCL.
    pub fn tax_on(&self, net_cents: i64) -> i64 {
        let net = Decimal::from(net_cents);
        let sscl = if self.sscl_enabled {
            &net * &self.sscl_rate
        } else {
            Decimal::from(0)
        };
        let vat = if self.vat_enabled {
            (&net + &sscl) * &self.vat_rate
        } else {
            Decimal::from(0)
        };
        (sscl + vat).with_scale(0).to_i64().unwrap_or_default()
    }
}
