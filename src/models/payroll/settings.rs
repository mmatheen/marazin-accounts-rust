use laravel::model::model;
use laravel::time::Timestamp;

/// A bank's bulk-transfer layout. `row` holds placeholders such as `{account_number}` and `{amount}` (spec 4.6).
#[model]
pub struct BankFileTemplate {
    pub id: u64,
    pub name: String,
    #[default]
    pub file_extension: String,
    pub header: Option<String>,
    pub row: String,
    pub footer: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Which ledger account each payroll journal line posts to, per unit.
#[model]
pub struct PayrollJournalAccount {
    pub id: u64,
    pub business_unit_id: Option<u64>,
    pub purpose: String,
    pub account_name: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
