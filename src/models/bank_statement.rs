use laravel::model::{HasMany, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RuleDirection {
    Any,
    MoneyIn,
    MoneyOut,
}

/// Categorises statement lines whose description contains `contains` (case ignored).
#[model]
pub struct BankRule {
    pub id: u64,
    pub money_account_id: Option<u64>,
    pub contains: String,
    pub direction: RuleDirection,
    pub account_id: u64,
    pub cost_centre_id: Option<u64>,
    pub description: Option<String>,
    #[default]
    pub priority: i32,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl BankRule {
    pub fn applies_to(&self, description: &str, amount_cents: i64) -> bool {
        let direction_fits = match self.direction {
            RuleDirection::Any => true,
            RuleDirection::MoneyIn => amount_cents > 0,
            RuleDirection::MoneyOut => amount_cents < 0,
        };
        direction_fits && description.to_lowercase().contains(&self.contains.to_lowercase())
    }
}

#[model]
pub struct BankStatementImport {
    pub id: u64,
    pub money_account_id: u64,
    pub file_name: String,
    #[default]
    pub line_count: i32,
    #[default]
    pub matched_count: i32,
    pub imported_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub lines: HasMany<BankStatementLine>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum StatementLineStatus {
    Unmatched,
    Matched,
    Reconciled,
    Ignored,
}

/// One line of a bank statement. `amount_cents` is positive for money in, negative for money out.
#[model]
pub struct BankStatementLine {
    pub id: u64,
    pub bank_statement_import_id: u64,
    pub money_account_id: u64,
    pub posted_on: Date,
    pub description: String,
    pub reference: Option<String>,
    pub amount_cents: i64,
    pub status: StatementLineStatus,
    pub journal_line_id: Option<u64>,
    pub bank_rule_id: Option<u64>,
    pub bank_reconciliation_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct BankReconciliation {
    pub id: u64,
    pub money_account_id: u64,
    pub statement_date: Date,
    pub statement_balance_cents: i64,
    pub book_balance_cents: i64,
    pub reconciled_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
