use laravel::model::create;
use laravel::prelude::*;

use super::authorize;
use crate::models::academy::{Mentor, MentorKind};
use crate::models::{Action, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewMentor {
    #[validate(required, max_length(255))]
    name: String,
    kind: MentorKind,
    employee_id: Option<u64>,
    #[validate(starts_with("+"), max_length(20))]
    phone: Option<String>,
    #[validate(max_length(50))]
    bank_account_no: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<Mentor>>> {
    authorize(&user, Action::View).await?;

    Ok(Json(Mentor::query().order_by(Mentor::name.asc()).get().await?))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewMentor>,
) -> laravel::Result<(StatusCode, Json<Mentor>)> {
    authorize(&user, Action::Create).await?;

    let mentor = create!(Mentor {
        name: input.name,
        kind: input.kind,
        employee_id: input.employee_id,
        phone: input.phone,
        bank_account_no: input.bank_account_no,
    })
    .await?;

    Ok((StatusCode::CREATED, Json(mentor)))
}
