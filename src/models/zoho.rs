use laravel::model::model;
use laravel::time::Timestamp;

/// One row of a Zoho Books CSV export, kept as-is until the cut-over posts it into
/// the ledger under the mapped accounts (spec 8).
#[model]
pub struct ZohoRecord {
    pub id: u64,
    pub entity: String,
    pub zoho_id: Option<String>,
    pub row_number: i32,
    pub payload: serde_json::Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// How a Zoho account maps to the redesigned chart of accounts, which the Head of
/// Finance signs off before the history import.
#[model]
pub struct ZohoAccountMapping {
    pub id: u64,
    pub zoho_account_name: String,
    pub zoho_account_type: Option<String>,
    pub account_code: Option<String>,
    pub business_unit_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
