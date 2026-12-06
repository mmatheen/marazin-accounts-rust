use laravel::prelude::*;
use laravel::time::civil::Date;

use super::authorize;
use crate::actions::academy::commissions::{self, NewTarget};
use crate::models::academy::{SalesAgent, SalesTarget};
use crate::models::{Action, User};

#[laravel::query]
#[derive(Default)]
pub struct TargetFilters {
    pub sales_agent_id: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SetTarget {
    #[validate(required, exists(SalesAgent::id))]
    sales_agent_id: u64,
    #[validate(required)]
    starts_on: Date,
    #[validate(required, after_or_equal(starts_on))]
    ends_on: Date,
    #[validate(min_value(1))]
    target_cents: i64,
    /// Commission below target, in basis points of net collections: 500 is 5%.
    #[validate(min_value(0), max_value(10000))]
    base_rate_bps: i32,
    /// Commission at or above target.
    #[validate(min_value(0), max_value(10000))]
    bonus_rate_bps: i32,
}

// Agents don't see their own targets (spec 5.8): these endpoints need Academy edit rights, which
// the starter roles give the sales manager and accounts, not agents.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<TargetFilters>,
) -> laravel::Result<Json<Vec<SalesTarget>>> {
    authorize(&user, Action::Edit).await?;

    let mut query = SalesTarget::query();

    if let Some(agent) = filters.sales_agent_id {
        query = query.filter(SalesTarget::sales_agent_id.eq(agent));
    }

    Ok(Json(query.order_by(SalesTarget::starts_on.desc()).get().await?))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<SetTarget>,
) -> laravel::Result<(StatusCode, Json<SalesTarget>)> {
    authorize(&user, Action::Edit).await?;

    let target = commissions::set_target(
        &user,
        NewTarget {
            sales_agent_id: input.sales_agent_id,
            starts_on: input.starts_on,
            ends_on: input.ends_on,
            target_cents: input.target_cents,
            base_rate_bps: input.base_rate_bps,
            bonus_rate_bps: input.bonus_rate_bps,
        },
    )
    .await?;

    Ok((StatusCode::CREATED, Json(target)))
}
