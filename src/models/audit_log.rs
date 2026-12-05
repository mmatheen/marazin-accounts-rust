use laravel::model::model;
use laravel::time::Timestamp;

/// One row per change. The table is append-only: a database trigger rejects updates and deletes.
#[model]
pub struct AuditLog {
    pub id: u64,
    pub user_id: Option<u64>,
    pub business_unit_id: Option<u64>,
    pub action: String,
    pub auditable_type: String,
    pub auditable_id: Option<u64>,
    pub before: Option<serde_json::Value>,
    pub after: Option<serde_json::Value>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: Timestamp,
}
