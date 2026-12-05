use laravel::db;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use super::authorize;
use crate::models::{Action, User};

#[derive(Debug, Serialize, db::FromRow)]
pub struct UncollectableRow {
    enrolment_id: i64,
    student_no: String,
    student_name: String,
    batch_code: String,
    dropped_on: Option<Date>,
    drop_reason: Option<String>,
    uncollectable_cents: i64,
}

/// Dropouts with a balance flagged "uncollectable outstanding" (spec 5.2).
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<UncollectableRow>>> {
    authorize(&user, Action::View).await?;

    let rows = db::query!(
        "SELECT e.id AS enrolment_id, s.student_no, s.name AS student_name, b.code AS batch_code,
                e.dropped_on, e.drop_reason, e.uncollectable_cents
         FROM academy_enrolments e
         JOIN academy_students s ON s.id = e.student_id
         JOIN academy_batches b ON b.id = e.batch_id
         WHERE e.status = 'dropped' AND e.uncollectable_cents > 0
         ORDER BY e.dropped_on DESC, e.id DESC"
    )
    .select_as::<UncollectableRow>()
    .await?;

    Ok(Json(rows))
}
