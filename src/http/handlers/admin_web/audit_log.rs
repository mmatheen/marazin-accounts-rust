use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::access;
use crate::models::{Action, AuditLog, Module, User};

#[laravel::query]
pub struct AuditFilters {
    action: Option<String>,
    user_id: Option<u64>,
    from: Option<Date>,
    to: Option<Date>,
}

/// Every recorded change, newest first. The log is append-only, so this screen only reads.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<AuditFilters>,
) -> laravel::Result<Page> {
    access::authorize(&user, Module::AuditLog, Action::View, None).await?;

    let mut query = AuditLog::query();
    if let Some(action) = filters.action.as_deref().filter(|action| !action.is_empty()) {
        query = query.filter(AuditLog::action.like(format!("{action}%")));
    }
    if let Some(user_id) = filters.user_id {
        query = query.filter(AuditLog::user_id.eq(user_id));
    }
    if let Some(from) = filters.from {
        query = query.filter(AuditLog::created_at.ge(from.in_tz("Asia/Colombo")?.timestamp()));
    }
    if let Some(to) = filters.to {
        query = query.filter(AuditLog::created_at.lt(to.tomorrow()?.in_tz("Asia/Colombo")?.timestamp()));
    }
    let entries = query.order_by(AuditLog::id.desc()).paginate(50).await?;

    let people: Vec<serde_json::Value> = User::query()
        .order_by(User::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|person| serde_json::json!({ "id": person.id, "name": person.name }))
        .collect();

    Ok(inertia::render(
        "Admin/AuditLog/Index",
        props! { entries, people, filters => serde_json::json!({
            "action": filters.action,
            "user_id": filters.user_id,
            "from": filters.from,
            "to": filters.to,
        }) },
    ))
}
