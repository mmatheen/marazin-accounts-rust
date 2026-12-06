use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use super::authorize;
use crate::models::academy::{Batch, Mentor, MentorAssignment, PaymentModel, PayoutTiming};
use crate::models::{Action, User};

#[laravel::query]
#[derive(Default)]
pub struct AssignmentFilters {
    pub batch_id: Option<u64>,
    pub mentor_id: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AssignMentor {
    #[validate(required, exists(Batch::id))]
    batch_id: u64,
    #[validate(required, exists(Mentor::id))]
    mentor_id: u64,
    model: PaymentModel,
    /// Revenue share in basis points: 2500 is 25%.
    #[serde(default)]
    #[validate(min_value(0), max_value(10000))]
    rate_bps: i32,
    /// The fixed amount, the hourly rate, or the rate per student, depending on the model.
    #[serde(default)]
    #[validate(min_value(0))]
    amount_cents: i64,
    #[validate(min_value(1))]
    sessions_from: Option<i32>,
    #[validate(gte(sessions_from))]
    sessions_to: Option<i32>,
    timing: PayoutTiming,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<AssignmentFilters>,
) -> laravel::Result<Json<Vec<MentorAssignment>>> {
    authorize(&user, Action::View).await?;

    let mut query = MentorAssignment::query();

    if let Some(batch) = filters.batch_id {
        query = query.filter(MentorAssignment::batch_id.eq(batch));
    }
    if let Some(mentor) = filters.mentor_id {
        query = query.filter(MentorAssignment::mentor_id.eq(mentor));
    }

    Ok(Json(query.order_by(MentorAssignment::id.asc()).get().await?))
}

/// Puts a mentor on a batch. One batch can have several mentors on different models, for example
/// sessions 1 to 14 hourly and 15 to 46 on a revenue share.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<AssignMentor>,
) -> laravel::Result<(StatusCode, Json<MentorAssignment>)> {
    authorize(&user, Action::Edit).await?;

    match input.model {
        PaymentModel::RevenueShare if input.rate_bps == 0 => invalid!(rate_bps => "Set the revenue share."),
        PaymentModel::Fixed | PaymentModel::Hourly | PaymentModel::PerHead if input.amount_cents == 0 => {
            invalid!(amount_cents => "Set the amount or rate.")
        }
        _ => {}
    }

    let assignment = create!(MentorAssignment {
        batch_id: input.batch_id,
        mentor_id: input.mentor_id,
        model: input.model,
        rate_bps: input.rate_bps,
        amount_cents: input.amount_cents,
        sessions_from: input.sessions_from,
        sessions_to: input.sessions_to,
        timing: input.timing,
    })
    .await?;

    Ok((StatusCode::CREATED, Json(assignment)))
}
