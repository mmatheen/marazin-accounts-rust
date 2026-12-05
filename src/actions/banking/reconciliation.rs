use laravel::db;
use laravel::model::create;
use laravel::time::civil::Date;
use serde::Serialize;

use super::{BankingError, book_balance};
use crate::models::{BankReconciliation, BankStatementLine, MoneyAccount, MoneyAccountKind, StatementLineStatus};

#[derive(Clone, Debug, Serialize)]
pub struct ReconciliationSummary {
    pub book_balance_cents: i64,
    /// Book movements not yet seen on any statement (cheques not presented, deposits in transit).
    pub uncleared_cents: i64,
    pub adjusted_book_cents: i64,
    pub statement_balance_cents: i64,
    pub unmatched_lines: i64,
}

impl ReconciliationSummary {
    pub fn agrees(&self) -> bool {
        self.unmatched_lines == 0 && self.adjusted_book_cents == self.statement_balance_cents
    }
}

/// Compares the books to a statement balance. For a card, give the statement balance as the
/// amount owed; it is compared as a negative balance.
pub async fn summarise(
    money: &MoneyAccount,
    statement_date: Date,
    statement_balance_cents: i64,
) -> laravel::Result<ReconciliationSummary> {
    let book_balance_cents = book_balance(money, statement_date).await?;
    let uncleared_cents = db::query!(
        "SELECT COALESCE(SUM(l.debit_cents - l.credit_cents), 0)::bigint
         FROM journal_lines l
         JOIN journal_entries e ON e.id = l.journal_entry_id
         WHERE l.account_id = {money.account_id}
           AND e.status = 'posted'
           AND e.basis IN ('both', 'accrual')
           AND e.entry_date <= {statement_date}
           AND NOT EXISTS (SELECT 1 FROM bank_statement_lines s WHERE s.journal_line_id = l.id)"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or_default();
    let unmatched_lines = BankStatementLine::query()
        .filter(BankStatementLine::money_account_id.eq(money.id))
        .filter(BankStatementLine::posted_on.le(statement_date))
        .filter(BankStatementLine::status.eq(StatementLineStatus::Unmatched))
        .count()
        .await? as i64;

    let statement_balance_cents = match money.kind {
        MoneyAccountKind::Card => -statement_balance_cents,
        _ => statement_balance_cents,
    };

    Ok(ReconciliationSummary {
        book_balance_cents,
        uncleared_cents,
        adjusted_book_cents: book_balance_cents - uncleared_cents,
        statement_balance_cents,
        unmatched_lines,
    })
}

/// Closes a reconciliation once every statement line up to the date is matched and the books,
/// less uncleared items, agree with the statement. Matched lines become reconciled.
pub async fn reconcile(
    money: &MoneyAccount,
    statement_date: Date,
    statement_balance_cents: i64,
    reconciled_by_id: Option<u64>,
) -> laravel::Result<(BankReconciliation, ReconciliationSummary)> {
    let summary = summarise(money, statement_date, statement_balance_cents).await?;
    if summary.unmatched_lines > 0 {
        return Err(BankingError::UnmatchedLines(summary.unmatched_lines).into());
    }
    if !summary.agrees() {
        return Err(BankingError::OutOfBalance {
            book: summary.adjusted_book_cents,
            statement: summary.statement_balance_cents,
        }
        .into());
    }

    db::transaction(async |_| {
        let reconciliation = create!(BankReconciliation {
            money_account_id: money.id,
            statement_date,
            statement_balance_cents,
            book_balance_cents: summary.book_balance_cents,
            reconciled_by_id,
        })
        .await?;

        db::query!(
            "UPDATE bank_statement_lines
             SET status = 'reconciled', bank_reconciliation_id = {reconciliation.id}, updated_at = now()
             WHERE money_account_id = {money.id} AND status = 'matched' AND posted_on <= {statement_date}"
        )
        .update()
        .await?;

        Ok((reconciliation, summary.clone()))
    })
    .await
}
