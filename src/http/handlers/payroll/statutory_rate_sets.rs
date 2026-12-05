use laravel::http::Created;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use super::authorize_any;
use crate::audit::{self, Entry};
use crate::models::payroll::{ApitBand, StatutoryRateSet};
use crate::models::{Action, Module, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewRateSet {
    #[validate(required, unique(StatutoryRateSet::effective_from))]
    pub effective_from: Date,
    #[validate(required, max_length(255))]
    pub label: String,
    #[validate(required, between(0.0, 1.0))]
    pub epf_employee: Decimal,
    #[validate(required, between(0.0, 1.0))]
    pub epf_employer: Decimal,
    #[validate(required, between(0.0, 1.0))]
    pub etf_employer: Decimal,
    #[validate(required, min_items(1), max_items(20))]
    pub apit_bands: Vec<Band>,
    #[validate(one_of("cents", "rupee"))]
    pub rounding: Option<String>,
}

#[laravel::input]
#[derive(Clone)]
pub struct Band {
    pub up_to: Option<Decimal>,
    #[validate(required, between(0.0, 1.0))]
    pub rate: Decimal,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<StatutoryRateSet>>> {
    authorize_any(&user, Module::Payroll, Action::View).await?;
    Ok(Json(
        StatutoryRateSet::query()
            .order_by(StatutoryRateSet::effective_from.desc())
            .get()
            .await?,
    ))
}

/// A budget change is a new rate set effective from the first of a month (spec 4.2). Annual APIT bands are cumulative
/// upper limits, ascending, with the last band open-ended.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewRateSet>,
) -> laravel::Result<Created<StatutoryRateSet>> {
    authorize_any(&user, Module::Settings, Action::Edit).await?;

    if input.effective_from.day() != 1 {
        invalid!(effective_from => "Rates take effect from the first day of a month.");
    }
    let open_ended = input.apit_bands.iter().filter(|b| b.up_to.is_none()).count();
    if open_ended != 1 || input.apit_bands.last().is_some_and(|b| b.up_to.is_some()) {
        invalid!(apit_bands => "Only the last band may be open-ended, and it must be.");
    }
    let limits: Vec<&Decimal> = input.apit_bands.iter().filter_map(|b| b.up_to.as_ref()).collect();
    if limits.windows(2).any(|pair| pair[0] >= pair[1]) {
        invalid!(apit_bands => "Band limits must go up.");
    }

    let set = laravel::db::transaction(async |_| {
        let set = create!(StatutoryRateSet {
            effective_from: input.effective_from,
            label: &input.label,
            epf_employee: &input.epf_employee,
            epf_employer: &input.epf_employer,
            etf_employer: &input.etf_employer,
            apit_bands: laravel::db::Json(
                input
                    .apit_bands
                    .iter()
                    .map(|b| ApitBand {
                        up_to: b.up_to.clone(),
                        rate: b.rate.clone()
                    })
                    .collect()
            ),
            rounding: input.rounding.clone().unwrap_or_else(|| "cents".into()),
        })
        .await?;
        audit::record(
            Some(&user),
            Entry::new("statutory_rates.created", "statutory_rate_set", set.id).after(&set),
        )
        .await?;
        Ok(set)
    })
    .await?;

    Ok(Created(set))
}
