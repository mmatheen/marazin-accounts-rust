use laravel::prelude::*;
use laravel::time::civil::Date;

use super::authorize;
use crate::actions::academy::mentor_payouts;
use crate::models::academy::{MentorAssignment, MentorPayout};
use crate::models::{Action, User};

#[laravel::query]
#[derive(Default)]
pub struct PayoutFilters {
    pub mentor_assignment_id: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CalculatePayout {
    #[validate(required, exists(MentorAssignment::id))]
    mentor_assignment_id: u64,
    #[validate(required)]
    through_on: Date,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<PayoutFilters>,
) -> laravel::Result<Json<Vec<MentorPayout>>> {
    authorize(&user, Action::View).await?;

    let mut query = MentorPayout::query();

    if let Some(assignment) = filters.mentor_assignment_id {
        query = query.filter(MentorPayout::mentor_assignment_id.eq(assignment));
    }

    Ok(Json(query.order_by(MentorPayout::id.desc()).limit(500).get().await?))
}

/// The payout with its statement: batch, students, collections, refunds deducted, amount due.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    mentor_payout: MentorPayout,
) -> laravel::Result<Json<MentorPayout>> {
    authorize(&user, Action::View).await?;

    Ok(Json(mentor_payout))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<CalculatePayout>,
) -> laravel::Result<(StatusCode, Json<MentorPayout>)> {
    authorize(&user, Action::Create).await?;

    let assignment = MentorAssignment::find_or_fail(input.mentor_assignment_id).await?;
    let payout = mentor_payouts::calculate(&user, assignment, input.through_on).await?;

    Ok((StatusCode::CREATED, Json(payout)))
}
