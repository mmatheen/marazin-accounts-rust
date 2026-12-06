use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use super::{abilities, accounts, colombo_today, cost_centres, locations, units};
use crate::actions::banking::{self as banking_actions};
use crate::http::handlers::bank_reconciliations::{self as reconciliations_api, NewReconciliation};
use crate::http::handlers::bank_rules::{self as rules_api, NewRule};
use crate::http::handlers::bank_statement_imports::{self as imports_api, NewImport};
use crate::http::handlers::bank_statement_line_matches::{self as matches_api, NewMatch};
use crate::http::handlers::bank_statement_lines::{self as lines_api, LineFilters};
use crate::http::handlers::fund_transfers::{self as transfers_api, NewFundTransfer};
use crate::http::handlers::money_accounts::{self as accounts_api, EditAccount, NewAccount};
use crate::http::handlers::petty_cash_counts::{self as counts_api, NewCount};
use crate::http::handlers::petty_cash_top_ups::{self as top_ups_api, NewTopUp};
use crate::http::handlers::petty_cash_vouchers::{self as vouchers_api, NewPettyCashVoucher};
use crate::models::{
    BankReconciliation, BankRule, BankStatementLine, Module, MoneyAccount, PettyCashCount, PettyCashVoucher,
    TransferStatus, User,
};

#[derive(Serialize)]
pub struct AccountRow {
    #[serde(flatten)]
    account: MoneyAccount,
    balance_cents: i64,
    last_reconciled_on: Option<laravel::time::civil::Date>,
}

async fn money_accounts(user: &User) -> laravel::Result<Vec<MoneyAccount>> {
    let Json(accounts) = accounts_api::index(Authenticated(user.clone())).await?;
    Ok(accounts)
}

pub async fn accounts_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let today = colombo_today()?;
    let mut rows = Vec::new();
    for account in money_accounts(&user).await? {
        let balance_cents = banking_actions::book_balance(&account, today).await?;
        let last_reconciled_on = BankReconciliation::query()
            .filter(BankReconciliation::money_account_id.eq(account.id))
            .order_by(BankReconciliation::statement_date.desc())
            .first()
            .await?
            .map(|reconciliation| reconciliation.statement_date);
        rows.push(AccountRow {
            account,
            balance_cents,
            last_reconciled_on,
        });
    }
    let ids: Vec<u64> = rows.iter().map(|row| row.account.id).collect();
    let counts = PettyCashCount::query()
        .filter(PettyCashCount::money_account_id.is_in(ids))
        .order_by(PettyCashCount::counted_on.desc())
        .limit(100)
        .get()
        .await?;
    let Json(transfers) = transfers_api::index(Authenticated(user.clone())).await?;
    Ok(inertia::render(
        "Banking/Index",
        props! {
            accounts => rows,
            transfers,
            counts,
            units => units().await?,
            locations => locations().await?,
            today,
            can => abilities(&user, Module::Banking).await?,
        },
    ))
}

pub async fn store_account(user: Authenticated<User>, input: Valid<NewAccount>) -> laravel::Result<Redirect> {
    let (_, Json(account)) = accounts_api::store(user, input).await?;
    inertia::flash("toast", format!("{} opened.", account.name))?;
    Ok(Redirect::to(format!("/banking/accounts/{}", account.id)))
}

pub async fn update_account(
    user: Authenticated<User>,
    money_account: MoneyAccount,
    input: Valid<EditAccount>,
) -> laravel::Result<Redirect> {
    let _ = accounts_api::update(user, money_account, input).await?;
    inertia::flash("toast", "Account updated.")?;
    Ok(Redirect::back())
}

/// An unmatched book line the user can pick when matching a statement line by hand.
#[derive(Serialize, laravel::db::FromRow)]
pub struct BookLine {
    id: u64,
    entry_date: laravel::time::civil::Date,
    memo: String,
    amount_cents: i64,
}

pub async fn account(
    Authenticated(user): Authenticated<User>,
    money_account: MoneyAccount,
    Query(filters): Query<LineFilters>,
) -> laravel::Result<Page> {
    let Json(money_account) = accounts_api::show(Authenticated(user.clone()), money_account).await?;
    let today = colombo_today()?;
    let balance_cents = banking_actions::book_balance(&money_account, today).await?;
    let Json(lines) = lines_api::index(Authenticated(user.clone()), money_account.clone(), Query(filters)).await?;
    let book_lines = laravel::db::query!(
        "SELECT l.id, e.entry_date, e.memo, (l.debit_cents - l.credit_cents)::bigint AS amount_cents
         FROM journal_lines l
         JOIN journal_entries e ON e.id = l.journal_entry_id
         WHERE l.account_id = {money_account.account_id}
           AND e.status = 'posted'
           AND e.basis IN ('both', 'accrual')
           AND NOT EXISTS (SELECT 1 FROM bank_statement_lines s WHERE s.journal_line_id = l.id)
         ORDER BY e.entry_date DESC, l.id DESC
         LIMIT 200"
    )
    .select_as::<BookLine>()
    .await?;
    let reconciliations = BankReconciliation::query()
        .filter(BankReconciliation::money_account_id.eq(money_account.id))
        .order_by(BankReconciliation::statement_date.desc())
        .get()
        .await?;
    let vouchers = PettyCashVoucher::query()
        .filter(PettyCashVoucher::money_account_id.eq(money_account.id))
        .order_by(PettyCashVoucher::spent_on.desc())
        .limit(50)
        .get()
        .await?;
    let counts = PettyCashCount::query()
        .filter(PettyCashCount::money_account_id.eq(money_account.id))
        .order_by(PettyCashCount::counted_on.desc())
        .limit(20)
        .get()
        .await?;
    Ok(inertia::render(
        "Banking/Accounts/Show",
        props! {
            account => money_account,
            balance_cents,
            lines,
            book_lines,
            reconciliations,
            vouchers,
            counts,
            others => money_accounts(&user).await?,
            accounts => accounts().await?,
            cost_centres => cost_centres().await?,
            locations => locations().await?,
            today,
            can => abilities(&user, Module::Banking).await?,
        },
    ))
}

pub async fn import_statement(
    user: Authenticated<User>,
    money_account: MoneyAccount,
    input: Valid<NewImport>,
) -> laravel::Result<Redirect> {
    let (_, Json(import)) = imports_api::store(user, money_account, input).await?;
    inertia::flash(
        "toast",
        format!(
            "Imported {} new lines; {} matched automatically.",
            import.line_count, import.matched_count
        ),
    )?;
    Ok(Redirect::back())
}

pub async fn match_line(
    user: Authenticated<User>,
    bank_statement_line: BankStatementLine,
    input: Valid<NewMatch>,
) -> laravel::Result<Redirect> {
    let _ = matches_api::store(user, bank_statement_line, input).await?;
    inertia::flash("toast", "Line matched.")?;
    Ok(Redirect::back())
}

pub async fn reconcile(
    user: Authenticated<User>,
    money_account: MoneyAccount,
    input: Valid<NewReconciliation>,
) -> laravel::Result<Redirect> {
    let _ = reconciliations_api::store(user, money_account, input).await?;
    inertia::flash("toast", "Reconciled. Matched lines are now marked reconciled.")?;
    Ok(Redirect::back())
}

pub async fn store_voucher(
    user: Authenticated<User>,
    money_account: MoneyAccount,
    input: Valid<NewPettyCashVoucher>,
) -> laravel::Result<Redirect> {
    let (_, Json(voucher)) = vouchers_api::store(user, money_account, input).await?;
    inertia::flash("toast", format!("Voucher {} recorded.", voucher.number))?;
    Ok(Redirect::back())
}

pub async fn store_count(
    user: Authenticated<User>,
    money_account: MoneyAccount,
    input: Valid<NewCount>,
) -> laravel::Result<Redirect> {
    let (_, Json(count)) = counts_api::store(user, money_account, input).await?;
    inertia::flash(
        "toast",
        if count.difference_cents == 0 {
            "Count agrees with the books.".to_string()
        } else {
            format!(
                "Count recorded; a difference of {:.2} went to cash over and short.",
                count.difference_cents as f64 / 100.0
            )
        },
    )?;
    Ok(Redirect::back())
}

pub async fn store_top_up(
    user: Authenticated<User>,
    money_account: MoneyAccount,
    input: Valid<NewTopUp>,
) -> laravel::Result<Redirect> {
    let (_, Json(response)) = top_ups_api::store(user, money_account, input).await?;
    inertia::flash("toast", transfer_message(response.status()))?;
    Ok(Redirect::back())
}

pub async fn store_transfer(user: Authenticated<User>, input: Valid<NewFundTransfer>) -> laravel::Result<Redirect> {
    let (_, Json(response)) = transfers_api::store(user, input).await?;
    inertia::flash("toast", transfer_message(response.status()))?;
    Ok(Redirect::back())
}

fn transfer_message(status: TransferStatus) -> &'static str {
    match status {
        TransferStatus::Completed => "Transfer posted.",
        _ => "Transfer sent for approval.",
    }
}

pub async fn rules(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let Json(rules) = rules_api::index(Authenticated(user.clone())).await?;
    Ok(inertia::render(
        "Banking/Rules/Index",
        props! {
            rules,
            money => money_accounts(&user).await?,
            accounts => accounts().await?,
            cost_centres => cost_centres().await?,
            can => abilities(&user, Module::Banking).await?,
        },
    ))
}

pub async fn store_rule(user: Authenticated<User>, input: Valid<NewRule>) -> laravel::Result<Redirect> {
    let _ = rules_api::store(user, input).await?;
    inertia::flash("toast", "Rule added. It applies to lines imported from now on.")?;
    Ok(Redirect::back())
}

pub async fn destroy_rule(user: Authenticated<User>, bank_rule: BankRule) -> laravel::Result<Redirect> {
    let _ = rules_api::destroy(user, bank_rule).await?;
    inertia::flash("toast", "Rule removed.")?;
    Ok(Redirect::back())
}
