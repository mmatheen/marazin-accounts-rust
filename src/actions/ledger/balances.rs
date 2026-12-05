use laravel::db;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{AccountType, Basis};

/// Which posted lines a report reads. With no unit the view is consolidated, and inter-unit
/// accounts (due from / due to) are left out because they cancel across the company.
#[derive(Clone, Debug)]
pub struct BalanceFilter {
    pub business_unit_id: Option<u64>,
    pub from: Option<Date>,
    pub to: Date,
    pub basis: Basis,
    pub location_id: Option<u64>,
    pub cost_centre_id: Option<u64>,
}

impl BalanceFilter {
    pub fn as_of(to: Date) -> Self {
        Self {
            business_unit_id: None,
            from: None,
            to,
            basis: Basis::Accrual,
            location_id: None,
            cost_centre_id: None,
        }
    }

    pub fn unit(mut self, business_unit_id: u64) -> Self {
        self.business_unit_id = Some(business_unit_id);
        self
    }

    pub fn from(mut self, from: Date) -> Self {
        self.from = Some(from);
        self
    }

    pub fn basis(mut self, basis: Basis) -> Self {
        self.basis = basis;
        self
    }

    fn bases(&self) -> [String; 2] {
        self.basis.included().map(|basis| basis_name(basis).to_owned())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, db::FromRow)]
pub struct AccountBalance {
    pub account_id: u64,
    pub code: String,
    pub name: String,
    pub account_type: AccountType,
    pub debit_cents: i64,
    pub credit_cents: i64,
}

impl AccountBalance {
    /// Positive when the account carries its normal balance (debit for assets and expenses).
    pub fn balance_cents(&self) -> i64 {
        if self.account_type.is_debit_normal() {
            self.debit_cents - self.credit_cents
        } else {
            self.credit_cents - self.debit_cents
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, db::FromRow)]
pub struct LedgerLine {
    pub journal_entry_id: u64,
    pub number: Option<String>,
    pub entry_date: Date,
    pub memo: String,
    pub description: Option<String>,
    pub debit_cents: i64,
    pub credit_cents: i64,
    pub running_balance_cents: i64,
}

/// Debit and credit totals per account for posted entries matching the filter.
pub async fn trial_balance(filter: &BalanceFilter) -> laravel::Result<Vec<AccountBalance>> {
    let BalanceFilter {
        business_unit_id,
        from,
        to,
        location_id,
        cost_centre_id,
        ..
    } = filter;
    let bases = filter.bases();

    db::query!(
        "SELECT a.id AS account_id, a.code, a.name, a.account_type,
                COALESCE(SUM(l.debit_cents), 0)::bigint AS debit_cents,
                COALESCE(SUM(l.credit_cents), 0)::bigint AS credit_cents
         FROM journal_lines l
         JOIN journal_entries e ON e.id = l.journal_entry_id
         JOIN accounts a ON a.id = l.account_id
         WHERE e.status = 'posted'
           AND e.basis IN ({...bases})
           AND e.entry_date <= {to}
           AND ({from}::date IS NULL OR e.entry_date >= {from})
           AND ({business_unit_id}::bigint IS NULL OR e.business_unit_id = {business_unit_id})
           AND ({business_unit_id}::bigint IS NOT NULL OR NOT a.is_inter_unit)
           AND ({location_id}::bigint IS NULL OR l.location_id = {location_id})
           AND ({cost_centre_id}::bigint IS NULL OR l.cost_centre_id = {cost_centre_id})
         GROUP BY a.id, a.code, a.name, a.account_type
         ORDER BY a.code"
    )
    .select_as::<AccountBalance>()
    .await
}

/// Every posted line on one account in the filter's range, with a running balance that
/// starts from the account's balance before `from`.
pub async fn account_lines(account_id: u64, filter: &BalanceFilter) -> laravel::Result<(i64, Vec<LedgerLine>)> {
    let BalanceFilter {
        business_unit_id,
        from,
        to,
        location_id,
        cost_centre_id,
        ..
    } = filter;
    let bases = filter.bases();

    let opening = match from {
        Some(from) => {
            let before = from.yesterday()?;
            db::query!(
                "SELECT COALESCE(SUM(l.debit_cents - l.credit_cents), 0)::bigint
                 FROM journal_lines l
                 JOIN journal_entries e ON e.id = l.journal_entry_id
                 WHERE l.account_id = {account_id}
                   AND e.status = 'posted'
                   AND e.basis IN ({...bases})
                   AND e.entry_date <= {before}
                   AND ({business_unit_id}::bigint IS NULL OR e.business_unit_id = {business_unit_id})
                   AND ({location_id}::bigint IS NULL OR l.location_id = {location_id})
                   AND ({cost_centre_id}::bigint IS NULL OR l.cost_centre_id = {cost_centre_id})"
            )
            .scalar::<i64>()
            .await?
            .unwrap_or(0)
        }
        None => 0,
    };

    let mut lines = db::query!(
        "SELECT e.id AS journal_entry_id, e.number, e.entry_date, e.memo, l.description,
                l.debit_cents, l.credit_cents, 0::bigint AS running_balance_cents
         FROM journal_lines l
         JOIN journal_entries e ON e.id = l.journal_entry_id
         WHERE l.account_id = {account_id}
           AND e.status = 'posted'
           AND e.basis IN ({...bases})
           AND e.entry_date <= {to}
           AND ({from}::date IS NULL OR e.entry_date >= {from})
           AND ({business_unit_id}::bigint IS NULL OR e.business_unit_id = {business_unit_id})
           AND ({location_id}::bigint IS NULL OR l.location_id = {location_id})
           AND ({cost_centre_id}::bigint IS NULL OR l.cost_centre_id = {cost_centre_id})
         ORDER BY e.entry_date, e.id, l.id"
    )
    .select_as::<LedgerLine>()
    .await?;

    let mut running = opening;
    for line in &mut lines {
        running += line.debit_cents - line.credit_cents;
        line.running_balance_cents = running;
    }

    Ok((opening, lines))
}

fn basis_name(basis: Basis) -> &'static str {
    match basis {
        Basis::Both => "both",
        Basis::Accrual => "accrual",
        Basis::Cash => "cash",
    }
}
