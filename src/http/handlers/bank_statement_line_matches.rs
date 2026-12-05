use laravel::prelude::*;
use laravel::validation::invalid;

use crate::access;
use crate::actions::banking;
use crate::models::{Account, Action, BankStatementLine, CostCentre, JournalLine, Module, MoneyAccount, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewMatch {
    /// Match to an existing book entry line...
    #[validate(exists(JournalLine::id))]
    journal_line_id: Option<u64>,
    /// ...or book the line against this account (bank charges, interest, direct debits).
    #[validate(exists(Account::id))]
    account_id: Option<u64>,
    #[validate(exists(CostCentre::id))]
    cost_centre_id: Option<u64>,
    #[validate(max_length(255))]
    memo: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    bank_statement_line: BankStatementLine,
    Valid(input): Valid<NewMatch>,
) -> laravel::Result<Json<BankStatementLine>> {
    let money = MoneyAccount::find_or_fail(bank_statement_line.money_account_id).await?;
    access::authorize(&user, Module::Banking, Action::Edit, Some(money.business_unit_id)).await?;

    let line = match (input.journal_line_id, input.account_id) {
        (Some(journal_line_id), None) => banking::match_line(&money, bank_statement_line, journal_line_id).await?,
        (None, Some(account_id)) => {
            let memo = input.memo.unwrap_or_else(|| bank_statement_line.description.clone());
            Box::pin(banking::categorise(
                &money,
                bank_statement_line,
                account_id,
                input.cost_centre_id,
                &memo,
                None,
            ))
            .await?
        }
        _ => invalid!(journal_line_id => "Give either a journal line to match or an account to book against."),
    };

    Ok(Json(line))
}
