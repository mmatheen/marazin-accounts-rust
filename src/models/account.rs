use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AccountType {
    Asset,
    Liability,
    Equity,
    Income,
    Expense,
}

impl AccountType {
    pub fn is_debit_normal(self) -> bool {
        matches!(self, AccountType::Asset | AccountType::Expense)
    }

    pub fn is_profit_and_loss(self) -> bool {
        matches!(self, AccountType::Income | AccountType::Expense)
    }
}

#[model]
pub struct Account {
    pub id: u64,
    pub code: String,
    pub name: String,
    pub account_type: AccountType,
    pub parent_id: Option<u64>,
    pub business_unit_id: Option<u64>,
    #[default]
    pub is_inter_unit: bool,
    #[default]
    pub is_active: bool,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Account {
    pub async fn by_code(code: &str) -> laravel::Result<Account> {
        Account::query().filter(Account::code.eq(code)).first_or_fail().await
    }

    pub fn is_usable_by(&self, business_unit_id: u64) -> bool {
        self.is_active && self.business_unit_id.is_none_or(|owner| owner == business_unit_id)
    }
}

#[factory(Account)]
pub struct AccountFactory;

impl AccountFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Account> {
        create!(Account {
            code: format!("9{}", fake.unique().number(100_000..999_999_i64)),
            name: fake.words(2),
            account_type: AccountType::Expense,
        })
    }
}

#[model(table = "ledger_account_mappings")]
pub struct AccountMapping {
    pub id: u64,
    pub key: String,
    pub business_unit_id: Option<u64>,
    pub account_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
