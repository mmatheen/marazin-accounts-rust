use laravel::db;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::Client;

#[derive(Clone, Debug, PartialEq, Serialize, db::FromRow)]
pub struct StatementRow {
    pub date: Date,
    pub kind: String,
    pub number: String,
    pub debit_cents: i64,
    pub credit_cents: i64,
    pub balance_cents: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Statement {
    pub client: Client,
    pub from: Date,
    pub to: Date,
    pub opening_balance_cents: i64,
    pub rows: Vec<StatementRow>,
    pub closing_balance_cents: i64,
}

/// A client's statement of account: invoices and refunds raise the balance, payments and credit
/// notes lower it.
pub async fn statement(client: Client, from: Date, to: Date) -> laravel::Result<Statement> {
    let client_id = client.id;

    let movements = db::query!(
        "SELECT * FROM (
            SELECT issued_on AS date, 'invoice' AS kind, number, total_cents AS debit_cents, 0::bigint AS credit_cents, id
              FROM invoices WHERE client_id = {client_id} AND number IS NOT NULL AND status <> 'void'
            UNION ALL
            SELECT received_on, 'payment', number, 0, amount_cents, id
              FROM client_payments WHERE client_id = {client_id}
            UNION ALL
            SELECT n.issued_on, 'credit_note', n.number, 0, n.amount_cents, n.id
              FROM credit_notes n JOIN invoices i ON i.id = n.invoice_id WHERE i.client_id = {client_id}
            UNION ALL
            SELECT r.paid_on, 'refund', COALESCE(i.number, ''), r.amount_cents, 0, r.id
              FROM client_refunds r JOIN invoices i ON i.id = r.invoice_id
             WHERE i.client_id = {client_id} AND r.status = 'paid'
         ) movements
         WHERE date <= {to}
         ORDER BY date, kind, id"
    )
    .select()
    .await?;

    let mut opening = 0;
    let mut rows = Vec::new();

    for movement in movements {
        let date: Date = movement.try_get("date")?;
        let debit: i64 = movement.try_get("debit_cents")?;
        let credit: i64 = movement.try_get("credit_cents")?;

        if date < from {
            opening += debit - credit;
            continue;
        }

        let balance = rows.last().map_or(opening, |row: &StatementRow| row.balance_cents) + debit - credit;
        rows.push(StatementRow {
            date,
            kind: movement.try_get("kind")?,
            number: movement.try_get("number")?,
            debit_cents: debit,
            credit_cents: credit,
            balance_cents: balance,
        });
    }

    let closing = rows.last().map_or(opening, |row| row.balance_cents);

    Ok(Statement {
        client,
        from,
        to,
        opening_balance_cents: opening,
        rows,
        closing_balance_cents: closing,
    })
}
