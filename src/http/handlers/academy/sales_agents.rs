use laravel::model::create;
use laravel::prelude::*;

use super::authorize;
use crate::models::academy::SalesAgent;
use crate::models::{Action, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewSalesAgent {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(exists(User::id))]
    user_id: Option<u64>,
    employee_id: Option<u64>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<SalesAgent>>> {
    authorize(&user, Action::View).await?;

    Ok(Json(SalesAgent::query().order_by(SalesAgent::name.asc()).get().await?))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewSalesAgent>,
) -> laravel::Result<(StatusCode, Json<SalesAgent>)> {
    authorize(&user, Action::Create).await?;

    let agent = create!(SalesAgent {
        name: input.name,
        user_id: input.user_id,
        employee_id: input.employee_id,
    })
    .await?;

    Ok((StatusCode::CREATED, Json(agent)))
}
