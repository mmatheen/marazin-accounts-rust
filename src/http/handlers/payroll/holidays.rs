use laravel::http::{Created, NoContent};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;

use super::authorize_any;
use crate::audit::{self, Entry};
use crate::models::payroll::{Holiday, HolidayKind};
use crate::models::{Action, Module, User};

#[laravel::query]
#[derive(Default)]
pub struct HolidayFilters {
    pub year: Option<i16>,
}

#[laravel::input(fills = Holiday)]
#[validate(authenticated)]
pub struct NewHoliday {
    #[validate(required, unique(Holiday::date))]
    pub date: Date,
    #[validate(required, max_length(255))]
    pub name: String,
    pub kind: HolidayKind,
}

/// The holiday calendar (public, bank, Poya and mercantile), maintained yearly (spec 4.3).
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<HolidayFilters>,
) -> laravel::Result<Json<Vec<Holiday>>> {
    authorize_any(&user, Module::Attendance, Action::View).await?;
    let mut query = Holiday::query();
    if let Some(year) = filters.year {
        query = query.filter(Holiday::date.between(Date::new(year, 1, 1)?, Date::new(year, 12, 31)?));
    }
    Ok(Json(query.order_by(Holiday::date.asc()).get().await?))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewHoliday>,
) -> laravel::Result<Created<Holiday>> {
    authorize_any(&user, Module::Attendance, Action::Create).await?;
    let holiday = create!(Holiday { ..input }).await?;
    audit::record(
        Some(&user),
        Entry::new("holiday.created", "holiday", holiday.id).after(&holiday),
    )
    .await?;
    Ok(Created(holiday))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, holiday: Holiday) -> laravel::Result<NoContent> {
    authorize_any(&user, Module::Attendance, Action::Delete).await?;
    audit::record(
        Some(&user),
        Entry::new("holiday.deleted", "holiday", holiday.id).before(&holiday),
    )
    .await?;
    holiday.delete().await?;
    Ok(NoContent)
}
