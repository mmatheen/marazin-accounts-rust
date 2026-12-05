use laravel::prelude::*;
use laravel::time::civil::Date;

use super::authorize;
use super::enrolments::EnrolmentAccount;
use crate::actions::academy::enrolments;
use crate::models::academy::Enrolment;
use crate::models::{Action, User};

#[laravel::input]
#[validate(authenticated)]
pub struct Dropout {
    #[validate(required)]
    dropped_on: Date,
    #[validate(required, max_length(2000))]
    reason: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    enrolment: Enrolment,
    Valid(input): Valid<Dropout>,
) -> laravel::Result<Json<EnrolmentAccount>> {
    authorize(&user, Action::Edit).await?;

    let enrolment = enrolments::drop_out(&user, enrolment, input.dropped_on, input.reason).await?;

    Ok(Json(EnrolmentAccount::load(enrolment.id).await?))
}
