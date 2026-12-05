use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::access;
use crate::audit::{self, Entry};
use crate::models::{Action, BusinessUnit, Module, TaxSetting, User};

#[laravel::input(fills = TaxSetting)]
#[validate(authenticated)]
pub struct EditTaxSetting {
    vat_enabled: Sometimes<bool>,
    vat_rate: Sometimes<Decimal>,
    sscl_enabled: Sometimes<bool>,
    sscl_rate: Sometimes<Decimal>,
    #[validate(max_length(50))]
    vat_number: Sometimes<Option<String>>,
}

async fn setting_for(unit: &BusinessUnit) -> laravel::Result<TaxSetting> {
    TaxSetting::first_or_create(
        TaxSetting::business_unit_id.eq(unit.id),
        create!(TaxSetting {
            vat_rate: "0.18".parse::<Decimal>().unwrap_or_default(),
            sscl_rate: "0.025".parse::<Decimal>().unwrap_or_default(),
            ..
        }),
    )
    .await
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    business_unit: BusinessUnit,
) -> laravel::Result<Json<TaxSetting>> {
    access::authorize(&user, Module::Ledger, Action::View, Some(business_unit.id)).await?;

    Ok(Json(setting_for(&business_unit).await?))
}

/// Turns VAT or SSCL on or off for a unit. New draft invoices pick the change up; issued
/// invoices keep the tax they were issued with.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    business_unit: BusinessUnit,
    Valid(input): Valid<EditTaxSetting>,
) -> laravel::Result<Json<TaxSetting>> {
    access::authorize(&user, Module::Ledger, Action::Approve, Some(business_unit.id)).await?;

    let mut setting = setting_for(&business_unit).await?;
    let before = setting.clone();
    update!(setting { ..input }).await?;
    audit::record(
        Some(&user),
        Entry::new("tax_setting.updated", "tax_setting", setting.id)
            .unit(business_unit.id)
            .before(&before)
            .after(&setting),
    )
    .await?;

    Ok(Json(setting))
}
