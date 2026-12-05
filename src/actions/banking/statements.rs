use std::io::Cursor;

use calamine::{Data, Reader};
use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::ToSpan;
use laravel::time::civil::{Date, date};

use super::BankingError;
use crate::actions::ledger::{self, Line, Posting};
use crate::models::{
    BankRule, BankStatementImport, BankStatementLine, Basis, JournalEntry, JournalLine, Location, MoneyAccount,
    StatementLineStatus,
};

/// How far apart a statement line and a book entry may be dated and still match automatically.
const MATCH_WINDOW_DAYS: i64 = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct ParsedLine {
    pub posted_on: Date,
    pub description: String,
    pub reference: Option<String>,
    pub amount_cents: i64,
}

/// Reads a CSV or Excel file into rows of cell text. Excel dates become `YYYY-MM-DD`.
pub fn read_rows(file_name: &str, bytes: Vec<u8>) -> Result<Vec<Vec<String>>, BankingError> {
    let extension = file_name.rsplit('.').next().unwrap_or_default().to_lowercase();
    match extension.as_str() {
        "csv" | "txt" => {
            let mut reader = csv::ReaderBuilder::new()
                .has_headers(false)
                .flexible(true)
                .from_reader(bytes.as_slice());
            reader
                .records()
                .enumerate()
                .map(|(index, record)| {
                    record
                        .map(|record| record.iter().map(|cell| cell.trim().to_string()).collect())
                        .map_err(|error| BankingError::BadRow {
                            row: index + 1,
                            problem: error.to_string(),
                        })
                })
                .collect()
        }
        "xlsx" | "xls" | "xlsm" => {
            let mut workbook =
                calamine::open_workbook_auto_from_rs(Cursor::new(bytes)).map_err(|_| BankingError::UnsupportedFile)?;
            let range = workbook
                .worksheet_range_at(0)
                .ok_or(BankingError::NoHeader)?
                .map_err(|_| BankingError::UnsupportedFile)?;
            Ok(range.rows().map(|row| row.iter().map(cell_text).collect()).collect())
        }
        _ => Err(BankingError::UnsupportedFile),
    }
}

fn cell_text(cell: &Data) -> String {
    match cell {
        Data::DateTime(value) => date(1899, 12, 30)
            .checked_add((value.as_f64().floor() as i64).days())
            .map(|day| day.to_string())
            .unwrap_or_default(),
        Data::Empty => String::new(),
        other => other.to_string().trim().to_string(),
    }
}

struct Columns {
    date: usize,
    description: usize,
    reference: Option<usize>,
    amount: Option<usize>,
    debit: Option<usize>,
    credit: Option<usize>,
}

fn find(headers: &[String], names: &[&str]) -> Option<usize> {
    headers
        .iter()
        .position(|header| names.iter().any(|name| header == name))
}

fn columns(row: &[String]) -> Option<Columns> {
    let headers: Vec<String> = row.iter().map(|cell| cell.trim().to_lowercase()).collect();
    let columns = Columns {
        date: find(
            &headers,
            &[
                "date",
                "txn date",
                "transaction date",
                "posting date",
                "value date",
                "tran date",
            ],
        )?,
        description: find(
            &headers,
            &[
                "description",
                "narration",
                "details",
                "particulars",
                "remarks",
                "transaction details",
            ],
        )?,
        reference: find(
            &headers,
            &["reference", "ref", "ref no", "cheque no", "chq no", "cheque number"],
        ),
        amount: find(&headers, &["amount", "amount (lkr)"]),
        debit: find(
            &headers,
            &["debit", "debits", "withdrawal", "withdrawals", "dr", "money out"],
        ),
        credit: find(
            &headers,
            &["credit", "credits", "deposit", "deposits", "cr", "money in"],
        ),
    };
    (columns.amount.is_some() || (columns.debit.is_some() && columns.credit.is_some())).then_some(columns)
}

fn parse_date(text: &str) -> Option<Date> {
    let text = text.split_whitespace().next()?;
    [
        "%Y-%m-%d", "%d/%m/%Y", "%d-%m-%Y", "%d.%m.%Y", "%d-%b-%Y", "%d %b %Y", "%d/%m/%y", "%Y/%m/%d",
    ]
    .iter()
    .find_map(|format| Date::strptime(format, text).ok())
}

/// Parses "1,234.50", "-1234.5", "(1,234.50)" or "1,234.50 DR" into signed cents.
fn parse_cents(text: &str) -> Option<i64> {
    let cleaned: String = text.chars().filter(|c| !matches!(c, ',' | ' ')).collect();
    if cleaned.is_empty() || cleaned == "-" {
        return None;
    }
    let upper = cleaned.to_uppercase();
    let (body, negative) = if let Some(inner) = upper.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
        (inner.to_string(), true)
    } else if let Some(inner) = upper.strip_suffix("DR") {
        (inner.to_string(), true)
    } else if let Some(inner) = upper.strip_suffix("CR") {
        (inner.to_string(), false)
    } else {
        (upper, false)
    };
    let value: Decimal = body.trim_start_matches("LKR").parse().ok()?;
    let cents = (value * Decimal::from(100)).with_scale(0).to_i64()?;
    Some(if negative { -cents } else { cents })
}

/// Turns statement rows into lines. The header row may sit below a few rows of bank letterhead.
/// Money in is positive; a file with separate debit and credit columns treats debit as money out.
pub fn parse_rows(rows: &[Vec<String>]) -> Result<Vec<ParsedLine>, BankingError> {
    let (header_index, columns) = rows
        .iter()
        .take(15)
        .enumerate()
        .find_map(|(index, row)| columns(row).map(|columns| (index, columns)))
        .ok_or(BankingError::NoHeader)?;

    let cell = |row: &Vec<String>, index: Option<usize>| index.and_then(|i| row.get(i)).map(|s| s.trim().to_string());
    let mut lines = Vec::new();
    for (index, row) in rows.iter().enumerate().skip(header_index + 1) {
        let row_number = index + 1;
        let date_text = cell(row, Some(columns.date)).unwrap_or_default();
        if date_text.is_empty() {
            continue;
        }
        let Some(posted_on) = parse_date(&date_text) else {
            return Err(BankingError::BadRow {
                row: row_number,
                problem: format!("cannot read the date \"{date_text}\""),
            });
        };

        let amount_cents = match columns.amount {
            Some(_) => cell(row, columns.amount).as_deref().and_then(parse_cents),
            None => {
                let credit = cell(row, columns.credit).as_deref().and_then(parse_cents).unwrap_or(0);
                let debit = cell(row, columns.debit).as_deref().and_then(parse_cents).unwrap_or(0);
                Some(credit.abs() - debit.abs())
            }
        };
        let Some(amount_cents) = amount_cents.filter(|cents| *cents != 0) else {
            return Err(BankingError::BadRow {
                row: row_number,
                problem: "has no amount".into(),
            });
        };

        lines.push(ParsedLine {
            posted_on,
            description: cell(row, Some(columns.description)).unwrap_or_default(),
            reference: cell(row, columns.reference).filter(|reference| !reference.is_empty()),
            amount_cents,
        });
    }

    Ok(lines)
}

/// Stores a statement, skipping lines already imported for this account, then matches what it can.
pub async fn import_statement(
    money: &MoneyAccount,
    file_name: &str,
    lines: Vec<ParsedLine>,
    imported_by_id: Option<u64>,
) -> laravel::Result<BankStatementImport> {
    db::transaction(async |_| {
        let mut import = create!(BankStatementImport {
            money_account_id: money.id,
            file_name,
            imported_by_id,
        })
        .await?;

        let mut line_count = 0;
        let mut matched_count = 0;
        for parsed in &lines {
            let duplicate = BankStatementLine::query()
                .filter(BankStatementLine::money_account_id.eq(money.id))
                .filter(BankStatementLine::posted_on.eq(parsed.posted_on))
                .filter(BankStatementLine::amount_cents.eq(parsed.amount_cents))
                .filter(BankStatementLine::description.eq(&parsed.description))
                .exists()
                .await?;
            if duplicate {
                continue;
            }

            let line = create!(BankStatementLine {
                bank_statement_import_id: import.id,
                money_account_id: money.id,
                posted_on: parsed.posted_on,
                description: &parsed.description,
                reference: parsed.reference.clone(),
                amount_cents: parsed.amount_cents,
                status: StatementLineStatus::Unmatched,
            })
            .await?;
            line_count += 1;
            if Box::pin(auto_match(money, line)).await?.status == StatementLineStatus::Matched {
                matched_count += 1;
            }
        }

        update!(import {
            line_count,
            matched_count
        })
        .await?;
        Ok(import)
    })
    .await
}

#[derive(db::FromRow)]
struct Candidate {
    id: u64,
}

/// Matches a line to an unmatched book entry of the same amount within a few days, or failing
/// that, books it through the first bank rule whose text it contains.
pub async fn auto_match(money: &MoneyAccount, line: BankStatementLine) -> laravel::Result<BankStatementLine> {
    let from = line.posted_on.checked_sub(MATCH_WINDOW_DAYS.days())?;
    let to = line.posted_on.checked_add(MATCH_WINDOW_DAYS.days())?;
    let money_in = line.amount_cents.max(0);
    let money_out = (-line.amount_cents).max(0);

    let candidate = db::query!(
        "SELECT l.id
         FROM journal_lines l
         JOIN journal_entries e ON e.id = l.journal_entry_id
         WHERE l.account_id = {money.account_id}
           AND e.status = 'posted'
           AND e.basis IN ('both', 'accrual')
           AND l.debit_cents = {money_in}
           AND l.credit_cents = {money_out}
           AND e.entry_date BETWEEN {from} AND {to}
           AND NOT EXISTS (SELECT 1 FROM bank_statement_lines s WHERE s.journal_line_id = l.id)
         ORDER BY abs(e.entry_date - {line.posted_on}), l.id
         LIMIT 1"
    )
    .select_as::<Candidate>()
    .await?
    .into_iter()
    .next();

    if let Some(candidate) = candidate {
        let mut line = line;
        update!(line {
            journal_line_id: Some(candidate.id),
            status: StatementLineStatus::Matched,
        })
        .await?;
        return Ok(line);
    }

    let rules = BankRule::query()
        .filter(BankRule::is_active.eq(true))
        .order_by(BankRule::priority)
        .order_by(BankRule::id)
        .get()
        .await?;
    let rule = rules.into_iter().find(|rule| {
        rule.money_account_id.is_none_or(|id| id == money.id) && rule.applies_to(&line.description, line.amount_cents)
    });

    match rule {
        Some(rule) => {
            let memo = rule.description.clone().unwrap_or_else(|| line.description.clone());
            Box::pin(categorise(
                money,
                line,
                rule.account_id,
                rule.cost_centre_id,
                &memo,
                Some(rule.id),
            ))
            .await
        }
        None => Ok(line),
    }
}

/// Books a statement line that has no entry yet (bank charges, interest, a direct debit)
/// against `account_id`, and matches the line to it.
pub async fn categorise(
    money: &MoneyAccount,
    mut line: BankStatementLine,
    account_id: u64,
    cost_centre_id: Option<u64>,
    memo: &str,
    bank_rule_id: Option<u64>,
) -> laravel::Result<BankStatementLine> {
    if line.status != StatementLineStatus::Unmatched {
        return Err(BankingError::AlreadyMatched.into());
    }
    let location_id = default_location(money.business_unit_id).await?;
    let cents = line.amount_cents.abs();
    let (bank_side, other_side) = if line.amount_cents > 0 {
        (Line::debit(money.account_id, cents), Line::credit(account_id, cents))
    } else {
        (Line::credit(money.account_id, cents), Line::debit(account_id, cents))
    };

    db::transaction(async |_| {
        let entry: JournalEntry = ledger::post(
            Posting::new(
                money.business_unit_id,
                location_id,
                line.posted_on,
                "bank_statement_line",
                memo,
            )
            .source_id(line.id)
            .basis(Basis::Both)
            .line(bank_side.clone().description(&line.description))
            .line(other_side.clone().cost_centre(cost_centre_id)),
        )
        .await?;
        let bank_line = JournalLine::query()
            .filter(JournalLine::journal_entry_id.eq(entry.id))
            .filter(JournalLine::account_id.eq(money.account_id))
            .first_or_fail()
            .await?;

        update!(line {
            journal_line_id: Some(bank_line.id),
            bank_rule_id,
            status: StatementLineStatus::Matched,
        })
        .await?;
        Ok(line)
    })
    .await
}

/// Matches a statement line to a book entry by hand.
pub async fn match_line(
    money: &MoneyAccount,
    mut line: BankStatementLine,
    journal_line_id: u64,
) -> laravel::Result<BankStatementLine> {
    if line.status != StatementLineStatus::Unmatched {
        return Err(BankingError::AlreadyMatched.into());
    }
    let journal_line = JournalLine::find_or_fail(journal_line_id).await?;
    let taken = BankStatementLine::query()
        .filter(BankStatementLine::journal_line_id.eq(journal_line_id))
        .exists()
        .await?;
    if taken
        || journal_line.account_id != money.account_id
        || journal_line.debit_cents - journal_line.credit_cents != line.amount_cents
    {
        return Err(BankingError::LineMismatch.into());
    }

    update!(line {
        journal_line_id: Some(journal_line_id),
        status: StatementLineStatus::Matched,
    })
    .await?;
    Ok(line)
}

/// Bank-side entries are booked at the unit's own location; Online if the unit has none.
async fn default_location(business_unit_id: u64) -> laravel::Result<u64> {
    let own = Location::query()
        .filter(Location::business_unit_id.eq(business_unit_id))
        .order_by(Location::id)
        .first()
        .await?;
    match own {
        Some(location) => Ok(location.id),
        None => Ok(Location::query().order_by(Location::id).first_or_fail().await?.id),
    }
}
