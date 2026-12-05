use laravel::db;
use laravel::model::create;
use laravel::time::civil::Date;

use super::BankingError;
use crate::models::{Account, AccountType, BusinessUnit, MoneyAccount, MoneyAccountKind};

#[derive(Clone, Debug)]
pub struct NewMoneyAccount {
    pub business_unit_id: u64,
    pub kind: MoneyAccountKind,
    pub name: String,
    pub bank_name: Option<String>,
    pub account_number: Option<String>,
    pub currency: String,
    pub float_cents: i64,
    pub custodian_id: Option<u64>,
}

/// Code ranges in the chart: banks under 1200, petty cash under 1120, cards (owed) under 2110.
fn code_range(kind: MoneyAccountKind) -> (u32, u32, AccountType) {
    match kind {
        MoneyAccountKind::Bank => (1201, 1299, AccountType::Asset),
        MoneyAccountKind::PettyCash => (1121, 1149, AccountType::Asset),
        MoneyAccountKind::Card => (2111, 2199, AccountType::Liability),
    }
}

/// Opens a bank account, petty cash box or card together with its own ledger account,
/// usable only by its unit.
pub async fn open_account(new: NewMoneyAccount) -> laravel::Result<MoneyAccount> {
    let (low, high, account_type) = code_range(new.kind);
    let unit = BusinessUnit::find_or_fail(new.business_unit_id).await?;

    db::transaction(async |_| {
        let taken = Account::query()
            .filter(Account::code.ge(low.to_string()))
            .filter(Account::code.le(high.to_string()))
            .order_by(Account::code.desc())
            .first()
            .await?;
        let code = match taken {
            Some(account) => account.code.parse::<u32>().unwrap_or(high) + 1,
            None => low,
        };
        if code > high {
            return Err(BankingError::NoFreeCode.into());
        }

        let account = create!(Account {
            code: code.to_string(),
            name: format!("{} {}", unit.code, new.name),
            account_type,
            business_unit_id: Some(new.business_unit_id),
        })
        .await?;

        create!(MoneyAccount {
            business_unit_id: new.business_unit_id,
            kind: new.kind,
            name: &new.name,
            bank_name: new.bank_name.clone(),
            account_number: new.account_number.clone(),
            currency: &new.currency,
            account_id: account.id,
            float_cents: new.float_cents,
            custodian_id: new.custodian_id,
        })
        .await
    })
    .await
}

/// Debit-minus-credit balance of the account's ledger account up to `as_of`. Positive is money
/// held; for a card a negative balance is the amount owed. Cash-basis twins of accrual entries are
/// left out so each movement counts once.
pub async fn book_balance(money: &MoneyAccount, as_of: Date) -> laravel::Result<i64> {
    db::query!(
        "SELECT COALESCE(SUM(l.debit_cents - l.credit_cents), 0)::bigint
         FROM journal_lines l
         JOIN journal_entries e ON e.id = l.journal_entry_id
         WHERE l.account_id = {money.account_id}
           AND e.status = 'posted'
           AND e.basis IN ('both', 'accrual')
           AND e.entry_date <= {as_of}"
    )
    .scalar::<i64>()
    .await
    .map(Option::unwrap_or_default)
}
