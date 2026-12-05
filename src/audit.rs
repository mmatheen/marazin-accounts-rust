//! The audit log: who changed what, when, from which device, with before and after values.

use laravel::context;
use laravel::http::{Next, middleware};
use laravel::model::create;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{AuditLog, User};

/// What an audit entry describes. `before` is empty for creations and `after` for deletions.
pub struct Entry<'a> {
    pub action: &'a str,
    pub subject_type: &'a str,
    pub subject_id: Option<u64>,
    pub business_unit_id: Option<u64>,
    pub before: Option<serde_json::Value>,
    pub after: Option<serde_json::Value>,
}

impl<'a> Entry<'a> {
    pub fn new(action: &'a str, subject_type: &'a str, subject_id: impl Into<Option<u64>>) -> Self {
        Self {
            action,
            subject_type,
            subject_id: subject_id.into(),
            business_unit_id: None,
            before: None,
            after: None,
        }
    }

    pub fn unit(mut self, unit: impl Into<Option<u64>>) -> Self {
        self.business_unit_id = unit.into();
        self
    }

    pub fn before(mut self, value: &impl Serialize) -> Self {
        self.before = serde_json::to_value(value).ok();
        self
    }

    pub fn after(mut self, value: &impl Serialize) -> Self {
        self.after = serde_json::to_value(value).ok();
        self
    }
}

/// Writes an audit entry. Call it inside the same transaction as the change it describes, so the
/// entry and the change commit or roll back together.
pub async fn record(actor: Option<&User>, entry: Entry<'_>) -> laravel::Result<AuditLog> {
    create!(AuditLog {
        user_id: actor.map(|user| user.id),
        business_unit_id: entry.business_unit_id,
        action: entry.action,
        auditable_type: entry.subject_type,
        auditable_id: entry.subject_id,
        before: entry.before,
        after: entry.after,
        ip_address: context::get_hidden::<String>(IP_ADDRESS),
        user_agent: context::get_hidden::<String>(USER_AGENT),
        created_at: laravel::now(),
    })
    .await
}

const IP_ADDRESS: &str = "audit.ip_address";
const USER_AGENT: &str = "audit.user_agent";

/// Remembers the client's IP address and device for any audit entry written during the request.
#[middleware]
pub async fn capture_device(request: Request, next: Next) -> Response {
    context::add_hidden(IP_ADDRESS, request.ip().to_string());

    if let Some(agent) = request.header("user-agent") {
        context::add_hidden(USER_AGENT, agent.to_owned());
    }

    next.run(request).await
}
