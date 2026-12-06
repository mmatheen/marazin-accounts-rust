use laravel::db;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use super::authorize;
use crate::models::{Action, User};

#[laravel::query]
pub struct Period {
    pub from: Date,
    pub to: Date,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct CollectionRow {
    received_on: Date,
    method: String,
    receipts: i64,
    amount_cents: i64,
}

/// Daily collections by payment method (spec 7.3, Academy reports).
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(period): Query<Period>,
) -> laravel::Result<Json<Vec<CollectionRow>>> {
    authorize(&user, Action::View).await?;

    let (from, to) = (period.from, period.to);

    let rows = db::query!(
        "SELECT received_on, method, COUNT(*)::bigint AS receipts, SUM(amount_cents)::bigint AS amount_cents
         FROM academy_payments
         WHERE received_on BETWEEN {from} AND {to}
         GROUP BY received_on, method
         ORDER BY received_on, method"
    )
    .select_as::<CollectionRow>()
    .await?;

    Ok(Json(rows))
}
