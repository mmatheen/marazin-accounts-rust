use laravel::prelude::*;
use laravel::time::civil::Date;

use super::authorize;
use super::enrolments::EnrolmentAccount;
use crate::actions::academy::transfers::{self, Transfer};
use crate::models::academy::{Batch, Enrolment, PlanStep};
use crate::models::{Action, User};

#[laravel::input]
#[validate(authenticated)]
pub struct BatchTransfer {
    #[validate(required, exists(Batch::id))]
    batch_id: u64,
    #[validate(required)]
    enrolled_on: Date,
    #[validate(min_items(1), max_items(36))]
    plan: Option<Vec<PlanStep>>,
    /// Kept from what was paid, as an additional deduction in the new batch.
    #[serde(default)]
    #[validate(min_value(0))]
    deduction_cents: i64,
    #[serde(default)]
    #[validate(min_value(0))]
    discount_cents: i64,
    #[validate(required_with(discount_cents), max_length(2000))]
    discount_description: Option<String>,
}

/// Moves the enrolment to another batch and responds with the new enrolment (spec 5.5).
pub async fn store(
    Authenticated(user): Authenticated<User>,
    enrolment: Enrolment,
    Valid(input): Valid<BatchTransfer>,
) -> laravel::Result<(StatusCode, Json<EnrolmentAccount>)> {
    authorize(&user, Action::Edit).await?;

    let billing = transfers::transfer(
        &user,
        enrolment,
        Transfer {
            batch_id: input.batch_id,
            enrolled_on: input.enrolled_on,
            plan: input.plan,
            deduction_cents: input.deduction_cents,
            discount_cents: input.discount_cents,
            discount_description: input.discount_description,
        },
    )
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(EnrolmentAccount::load(billing.enrolment.id).await?),
    ))
}
