//! Financial statements built on the ledger's balances (spec 7.3, financial group).
//! Every report works per unit or consolidated, on cash or accrual basis.

use laravel::numeric::Decimal;

use laravel::model::Relation;

use crate::actions::ledger::{self, AccountBalance, BalanceFilter, fiscal_year_start};
use crate::models::{Account, AccountType, Basis, BusinessUnit, EntryStatus, JournalEntry, JournalLine};
use crate::support::reports::{Cell, Report};

pub async fn profit_and_loss(filter: &BalanceFilter) -> laravel::Result<Report> {
    let filter = with_default_start(filter);
    let balances = ledger::trial_balance(&filter).await?;

    let mut report = header("Profit and loss", &filter)
        .await?
        .text_column("Account")
        .number_column("Amount (LKR)");
    let income = section(&mut report, "Income", &balances, AccountType::Income);
    let expenses = section(&mut report, "Expenses", &balances, AccountType::Expense);
    report.total([Cell::text("Net profit"), Cell::Money(cents(income - expenses))]);

    Ok(report)
}

/// Assets against liabilities and equity at `filter.to`. Profit is not closed into
/// retained earnings by an entry, so earlier years' and this year's profit are
/// worked out here.
pub async fn balance_sheet(filter: &BalanceFilter) -> laravel::Result<Report> {
    let as_of = BalanceFilter {
        from: None,
        ..filter.clone()
    };
    let balances = ledger::trial_balance(&as_of).await?;
    let year_start = fiscal_year_start(filter.to);
    let this_year = ledger::trial_balance(&BalanceFilter {
        from: Some(year_start),
        ..as_of.clone()
    })
    .await?;

    let mut report = Report::new("Balance sheet")
        .detail(format!(
            "{} · as at {}",
            scope_label(filter).await?,
            filter.to.strftime("%d %B %Y")
        ))
        .detail(basis_label(filter.basis))
        .text_column("Account")
        .number_column("Amount (LKR)");

    let assets = section(&mut report, "Assets", &balances, AccountType::Asset);
    let liabilities = section(&mut report, "Liabilities", &balances, AccountType::Liability);

    report.section("Equity");
    let mut equity = rows(&mut report, &balances, AccountType::Equity);
    let profit_to_date = profit(&balances);
    let profit_this_year = profit(&this_year);
    report.row([
        Cell::text("Profit of earlier years"),
        Cell::Money(cents(profit_to_date - profit_this_year)),
    ]);
    report.row([
        Cell::text("Profit for the year to date"),
        Cell::Money(cents(profit_this_year)),
    ]);
    equity += profit_to_date;
    report.total([Cell::text("Total equity"), Cell::Money(cents(equity))]);

    report.total([Cell::text("Total assets"), Cell::Money(cents(assets))]);
    report.total([
        Cell::text("Total liabilities and equity"),
        Cell::Money(cents(liabilities + equity)),
    ]);

    Ok(report)
}

/// Cash flow by the direct method on cash-basis entries: what came in and went out
/// of cash and bank accounts, and from where.
pub async fn cash_flow(filter: &BalanceFilter) -> laravel::Result<Report> {
    let filter = BalanceFilter {
        basis: Basis::Cash,
        ..with_default_start(filter)
    };
    let from = filter.from.expect("defaulted above");
    let opening_filter = BalanceFilter {
        from: None,
        to: from.yesterday()?,
        ..filter.clone()
    };

    let opening: i64 = ledger::trial_balance(&opening_filter)
        .await?
        .iter()
        .filter(|row| is_cash(&row.code))
        .map(|row| row.debit_cents - row.credit_cents)
        .sum();
    let movements = ledger::trial_balance(&filter).await?;

    let mut report = header("Cash flow", &filter)
        .await?
        .text_column("")
        .number_column("Amount (LKR)");
    report.row([Cell::text("Cash and bank at the start"), Cell::Money(cents(opening))]);

    let receipts = flow(&mut report, "Receipts", &movements, |row| {
        row.account_type == AccountType::Income
    });
    let payments = flow(&mut report, "Payments", &movements, |row| {
        row.account_type == AccountType::Expense
    });
    let other = flow(
        &mut report,
        "Other movements (loans, capital, balances)",
        &movements,
        |row| !row.account_type.is_profit_and_loss() && !is_cash(&row.code),
    );

    let net = receipts + payments + other;
    report.total([Cell::text("Net change in cash and bank"), Cell::Money(cents(net))]);
    report.total([
        Cell::text("Cash and bank at the end"),
        Cell::Money(cents(opening + net)),
    ]);

    Ok(report)
}

pub async fn trial_balance(filter: &BalanceFilter) -> laravel::Result<Report> {
    let balances = ledger::trial_balance(filter).await?;

    let mut report = header("Trial balance", filter)
        .await?
        .text_column("Code")
        .text_column("Account")
        .number_column("Debit")
        .number_column("Credit");
    for row in &balances {
        let net = row.debit_cents - row.credit_cents;
        report.row([
            Cell::text(&row.code),
            Cell::text(&row.name),
            if net > 0 { Cell::Money(cents(net)) } else { Cell::Empty },
            if net < 0 { Cell::Money(cents(-net)) } else { Cell::Empty },
        ]);
    }
    let debits: i64 = balances
        .iter()
        .map(|row| (row.debit_cents - row.credit_cents).max(0))
        .sum();
    let credits: i64 = balances
        .iter()
        .map(|row| (row.credit_cents - row.debit_cents).max(0))
        .sum();
    report.total([
        Cell::text(""),
        Cell::text("Total"),
        Cell::Money(cents(debits)),
        Cell::Money(cents(credits)),
    ]);

    Ok(report)
}

pub async fn general_ledger(account: &Account, filter: &BalanceFilter) -> laravel::Result<Report> {
    let filter = with_default_start(filter);
    let (opening, lines) = ledger::account_lines(account.id, &filter).await?;

    let mut report = header(&format!("General ledger: {} {}", account.code, account.name), &filter)
        .await?
        .text_column("Date")
        .text_column("Entry")
        .text_column("Details")
        .number_column("Debit")
        .number_column("Credit")
        .number_column("Balance");
    report.row([
        Cell::Empty,
        Cell::Empty,
        Cell::text("Opening balance"),
        Cell::Empty,
        Cell::Empty,
        Cell::Money(cents(opening)),
    ]);
    for line in &lines {
        report.row([
            Cell::text(line.entry_date.strftime("%d/%m/%Y").to_string()),
            Cell::text(line.number.clone().unwrap_or_default()),
            Cell::text(line.description.clone().unwrap_or_else(|| line.memo.clone())),
            amount(line.debit_cents),
            amount(line.credit_cents),
            Cell::Money(cents(line.running_balance_cents)),
        ]);
    }

    Ok(report)
}

/// Every posted entry in the range, line by line.
pub async fn day_book(filter: &BalanceFilter) -> laravel::Result<Report> {
    let from = filter.from.unwrap_or(filter.to);
    let mut query = JournalEntry::query()
        .filter(JournalEntry::status.eq(EntryStatus::Posted))
        .filter(JournalEntry::basis.is_in(filter.basis.included()))
        .filter(JournalEntry::entry_date.between(from, filter.to))
        .with(JournalEntry::lines.with(JournalLine::account))
        .order_by(JournalEntry::entry_date)
        .order_by(JournalEntry::id);
    if let Some(unit) = filter.business_unit_id {
        query = query.filter(JournalEntry::business_unit_id.eq(unit));
    }

    let mut report = header(
        "Day book",
        &BalanceFilter {
            from: Some(from),
            ..filter.clone()
        },
    )
    .await?
    .text_column("Date")
    .text_column("Entry")
    .text_column("Account")
    .text_column("Details")
    .number_column("Debit")
    .number_column("Credit");
    for entry in query.get().await? {
        for (index, line) in entry.lines.iter().enumerate() {
            let first = index == 0;
            report.row([
                if first {
                    Cell::text(entry.entry_date.strftime("%d/%m/%Y").to_string())
                } else {
                    Cell::Empty
                },
                if first {
                    Cell::text(entry.number.clone().unwrap_or_default())
                } else {
                    Cell::Empty
                },
                Cell::text(format!("{} {}", line.account.code, line.account.name)),
                Cell::text(line.description.clone().unwrap_or_else(|| entry.memo.clone())),
                amount(line.debit_cents),
                amount(line.credit_cents),
            ]);
        }
    }

    Ok(report)
}

/// Cash on hand, undeposited cash and bank accounts, by their code range in the draft
/// chart (11xx and 12xx). Revisit when the Head of Finance signs off the chart...
fn is_cash(code: &str) -> bool {
    code.starts_with("11") || code.starts_with("12")
}

fn with_default_start(filter: &BalanceFilter) -> BalanceFilter {
    BalanceFilter {
        from: Some(filter.from.unwrap_or_else(|| fiscal_year_start(filter.to))),
        ..filter.clone()
    }
}

async fn header(title: &str, filter: &BalanceFilter) -> laravel::Result<Report> {
    let range = match filter.from {
        Some(from) => format!("{} to {}", from.strftime("%d %B %Y"), filter.to.strftime("%d %B %Y")),
        None => format!("to {}", filter.to.strftime("%d %B %Y")),
    };

    Ok(Report::new(title)
        .detail(format!("{} · {range}", scope_label(filter).await?))
        .detail(basis_label(filter.basis)))
}

async fn scope_label(filter: &BalanceFilter) -> laravel::Result<String> {
    Ok(match filter.business_unit_id {
        Some(unit) => BusinessUnit::find_or_fail(unit).await?.name,
        None => "Consolidated".to_string(),
    })
}

fn basis_label(basis: Basis) -> &'static str {
    match basis {
        Basis::Cash => "Cash basis",
        _ => "Accrual basis",
    }
}

fn section(report: &mut Report, heading: &str, balances: &[AccountBalance], account_type: AccountType) -> i64 {
    report.section(heading);
    let total = rows(report, balances, account_type);
    report.total([
        Cell::text(format!("Total {}", heading.to_lowercase())),
        Cell::Money(cents(total)),
    ]);
    total
}

fn rows(report: &mut Report, balances: &[AccountBalance], account_type: AccountType) -> i64 {
    let mut total = 0;
    for row in balances
        .iter()
        .filter(|row| row.account_type == account_type && row.balance_cents() != 0)
    {
        report.row([
            Cell::text(format!("{} {}", row.code, row.name)),
            Cell::Money(cents(row.balance_cents())),
        ]);
        total += row.balance_cents();
    }
    total
}

/// Inflow is positive: credits to the other side of a cash movement.
fn flow(report: &mut Report, heading: &str, rows: &[AccountBalance], include: impl Fn(&AccountBalance) -> bool) -> i64 {
    report.section(heading);
    let mut total = 0;
    for row in rows.iter().filter(|row| include(row)) {
        let inflow = row.credit_cents - row.debit_cents;
        if inflow != 0 {
            report.row([
                Cell::text(format!("{} {}", row.code, row.name)),
                Cell::Money(cents(inflow)),
            ]);
            total += inflow;
        }
    }
    total
}

fn profit(balances: &[AccountBalance]) -> i64 {
    balances
        .iter()
        .map(|row| match row.account_type {
            AccountType::Income => row.balance_cents(),
            AccountType::Expense => -row.balance_cents(),
            _ => 0,
        })
        .sum()
}

fn amount(cents_value: i64) -> Cell {
    if cents_value == 0 {
        Cell::Empty
    } else {
        Cell::Money(cents(cents_value))
    }
}

fn cents(value: i64) -> Decimal {
    Decimal::from(value) / Decimal::from(100)
}
