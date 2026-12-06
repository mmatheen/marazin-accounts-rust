use laravel::db;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use super::authorize;
use crate::models::{Action, User};

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Grouping {
    #[default]
    Student,
    Batch,
    Course,
}

#[laravel::query]
#[derive(Default)]
pub struct OutstandingFilters {
    pub group: Option<Grouping>,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct OutstandingRow {
    id: i64,
    name: String,
    due_cents: i64,
    not_yet_due_cents: i64,
}

/// What active students owe, split into instalments already due (on the books) and those still to
/// come, by student, batch or course (spec 7.3). Dropouts are on the uncollectable report.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<OutstandingFilters>,
) -> laravel::Result<Json<Vec<OutstandingRow>>> {
    authorize(&user, Action::View).await?;

    let group = match filters.group.unwrap_or_default() {
        Grouping::Student => "student",
        Grouping::Batch => "batch",
        Grouping::Course => "course",
    };

    let rows = db::query!(
        "SELECT CASE {group} WHEN 'batch' THEN b.id WHEN 'course' THEN c.id ELSE s.id END AS id,
                CASE {group} WHEN 'batch' THEN b.code WHEN 'course' THEN c.name ELSE s.name END AS name,
                COALESCE(SUM(i.amount_cents - i.paid_cents) FILTER (WHERE i.status = 'due'), 0)::bigint AS due_cents,
                COALESCE(SUM(i.amount_cents - i.paid_cents) FILTER (WHERE i.status = 'scheduled'), 0)::bigint
                    AS not_yet_due_cents
         FROM academy_installments i
         JOIN academy_invoices inv ON inv.id = i.invoice_id
         JOIN academy_enrolments e ON e.id = inv.enrolment_id
         JOIN academy_students s ON s.id = e.student_id
         JOIN academy_batches b ON b.id = e.batch_id
         JOIN academy_courses c ON c.id = b.course_id
         WHERE e.status = 'active' AND i.status IN ('due', 'scheduled')
         GROUP BY 1, 2
         HAVING SUM(i.amount_cents - i.paid_cents) > 0
         ORDER BY 2"
    )
    .select_as::<OutstandingRow>()
    .await?;

    Ok(Json(rows))
}
