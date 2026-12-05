use std::collections::BTreeMap;

use laravel::prelude::*;

use super::authorize;
use crate::actions::academy::cash::{self, NewHandover};
use crate::models::academy::CashHandover;
use crate::models::{Action, User};

#[laravel::input]
#[validate(authenticated)]
pub struct HandOver {
    #[validate(required, min_items(1), max_items(500))]
    payment_ids: Vec<u64>,
    #[validate(required, exists(User::id))]
    received_by: u64,
    /// Note or coin value in rupees mapped to how many, like `{"5000": 3, "100": 4}`.
    #[validate(required)]
    denominations: BTreeMap<String, i64>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<CashHandover>>> {
    authorize(&user, Action::View).await?;

    Ok(Json(
        CashHandover::query()
            .order_by(CashHandover::id.desc())
            .limit(200)
            .get()
            .await?,
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<HandOver>,
) -> laravel::Result<(StatusCode, Json<CashHandover>)> {
    authorize(&user, Action::Create).await?;

    let handover = cash::hand_over(
        &user,
        NewHandover {
            payment_ids: input.payment_ids,
            received_by: input.received_by,
            denominations: input.denominations,
        },
    )
    .await?;

    Ok((StatusCode::CREATED, Json(handover)))
}
