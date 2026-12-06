use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;

use super::authorize;
use crate::models::academy::{Batch, Course};
use crate::models::{Action, Location, User};

#[laravel::query]
#[derive(Default)]
pub struct BatchFilters {
    pub course_id: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewBatch {
    #[validate(required, exists(Course::id))]
    course_id: u64,
    #[validate(required, max_length(50), unique(Batch::code))]
    code: String,
    #[validate(required, exists(Location::id))]
    location_id: u64,
    #[validate(required)]
    starts_on: Date,
    #[validate(required, after_or_equal(starts_on))]
    ends_on: Date,
    /// Months the course fee is spread over; the course's duration when left out.
    #[validate(min_value(1), max_value(60))]
    revenue_months: Option<i32>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<BatchFilters>,
) -> laravel::Result<Json<Vec<Batch>>> {
    authorize(&user, Action::View).await?;

    let mut query = Batch::query();

    if let Some(course) = filters.course_id {
        query = query.filter(Batch::course_id.eq(course));
    }

    Ok(Json(query.order_by(Batch::starts_on.desc()).get().await?))
}

pub async fn show(Authenticated(user): Authenticated<User>, batch: Batch) -> laravel::Result<Json<Batch>> {
    authorize(&user, Action::View).await?;

    Ok(Json(batch))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewBatch>,
) -> laravel::Result<(StatusCode, Json<Batch>)> {
    authorize(&user, Action::Create).await?;

    let course = Course::find_or_fail(input.course_id).await?;

    let batch = create!(Batch {
        course_id: course.id,
        code: input.code,
        location_id: input.location_id,
        starts_on: input.starts_on,
        ends_on: input.ends_on,
        revenue_months: input.revenue_months.unwrap_or(course.duration_months),
    })
    .await?;

    Ok((StatusCode::CREATED, Json(batch)))
}
