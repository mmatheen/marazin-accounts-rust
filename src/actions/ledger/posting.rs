use std::collections::HashMap;

use laravel::db;
use laravel::model::{create, row, update};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;

use super::{LedgerError, periods};
use crate::actions::numbering;
use crate::models::{Account, AccountMapping, Basis, EntryStatus, JournalEntry, JournalLine, Location};

/// A balanced journal entry for one unit's books, in LKR cents.
#[derive(Clone, Debug)]
pub struct Posting {
    pub business_unit_id: u64,
    pub location_id: u64,
    pub date: Date,
    pub basis: Basis,
    pub source_type: String,
    pub source_id: Option<u64>,
    pub memo: String,
    pub created_by_id: Option<u64>,
    pub lines: Vec<Line>,
}

impl Posting {
    pub fn new(
        business_unit_id: u64,
        location_id: u64,
        date: Date,
        source_type: impl Into<String>,
        memo: impl Into<String>,
    ) -> Self {
        Self {
            business_unit_id,
            location_id,
            date,
            basis: Basis::Both,
            source_type: source_type.into(),
            source_id: None,
            memo: memo.into(),
            created_by_id: None,
            lines: Vec::new(),
        }
    }

    pub fn source_id(mut self, source_id: u64) -> Self {
        self.source_id = Some(source_id);
        self
    }

    pub fn basis(mut self, basis: Basis) -> Self {
        self.basis = basis;
        self
    }

    pub fn created_by(mut self, user_id: u64) -> Self {
        self.created_by_id = Some(user_id);
        self
    }

    pub fn line(mut self, line: Line) -> Self {
        self.lines.push(line);
        self
    }

    pub fn lines(mut self, lines: impl IntoIterator<Item = Line>) -> Self {
        self.lines.extend(lines);
        self
    }

    pub fn check_balanced(&self) -> Result<(), LedgerError> {
        if self.lines.len() < 2 {
            return Err(LedgerError::TooFewLines);
        }

        for (index, line) in self.lines.iter().enumerate() {
            if !line.is_one_sided() {
                return Err(LedgerError::OneSidedLine(index));
            }
        }

        let debits: i64 = self.lines.iter().map(|line| line.debit_cents).sum();
        let credits: i64 = self.lines.iter().map(|line| line.credit_cents).sum();

        if debits != credits {
            return Err(LedgerError::Unbalanced { debits, credits });
        }

        Ok(())
    }
}

/// An account given by its id, or by a symbolic key such as `academy.receivables`
/// that `ledger_account_mappings` resolves per unit.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum AccountRef {
    Id(u64),
    Key(String),
}

impl From<u64> for AccountRef {
    fn from(id: u64) -> Self {
        AccountRef::Id(id)
    }
}

impl From<&Account> for AccountRef {
    fn from(account: &Account) -> Self {
        AccountRef::Id(account.id)
    }
}

impl From<&str> for AccountRef {
    fn from(key: &str) -> Self {
        AccountRef::Key(key.to_owned())
    }
}

impl From<String> for AccountRef {
    fn from(key: String) -> Self {
        AccountRef::Key(key)
    }
}

#[derive(Clone, Debug)]
pub struct Line {
    pub account: AccountRef,
    pub debit_cents: i64,
    pub credit_cents: i64,
    pub location_id: Option<u64>,
    pub cost_centre_id: Option<u64>,
    pub counterparty_unit_id: Option<u64>,
    pub description: Option<String>,
    pub foreign: Option<ForeignAmount>,
}

/// The original-currency side of an LKR line, such as a USD Meta ads charge.
#[derive(Clone, Debug)]
pub struct ForeignAmount {
    pub currency: String,
    pub amount_cents: i64,
    pub rate: Decimal,
}

impl Line {
    pub fn debit(account: impl Into<AccountRef>, cents: i64) -> Self {
        Self::new(account.into(), cents, 0)
    }

    pub fn credit(account: impl Into<AccountRef>, cents: i64) -> Self {
        Self::new(account.into(), 0, cents)
    }

    fn new(account: AccountRef, debit_cents: i64, credit_cents: i64) -> Self {
        Self {
            account,
            debit_cents,
            credit_cents,
            location_id: None,
            cost_centre_id: None,
            counterparty_unit_id: None,
            description: None,
            foreign: None,
        }
    }

    pub fn location(mut self, location_id: u64) -> Self {
        self.location_id = Some(location_id);
        self
    }

    pub fn cost_centre(mut self, cost_centre_id: Option<u64>) -> Self {
        self.cost_centre_id = cost_centre_id;
        self
    }

    pub fn counterparty_unit(mut self, business_unit_id: u64) -> Self {
        self.counterparty_unit_id = Some(business_unit_id);
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn foreign(mut self, currency: impl Into<String>, amount_cents: i64, rate: Decimal) -> Self {
        self.foreign = Some(ForeignAmount {
            currency: currency.into(),
            amount_cents,
            rate,
        });
        self
    }

    pub fn is_one_sided(&self) -> bool {
        (self.debit_cents > 0 && self.credit_cents == 0) || (self.credit_cents > 0 && self.debit_cents == 0)
    }

    pub fn reversed(&self) -> Self {
        Self {
            debit_cents: self.credit_cents,
            credit_cents: self.debit_cents,
            ..self.clone()
        }
    }
}

/// Posts a balanced entry to the ledger. Posting the same `(source_type, source_id, basis)`
/// again returns the entry already posted, so callers may safely retry.
pub async fn post(posting: Posting) -> laravel::Result<JournalEntry> {
    posting.check_balanced()?;

    // Boxed so callers several transactions deep don't carry this future on their stack...
    Box::pin(db::transaction(async |_| {
        if let Some(existing) = existing_entry(&posting).await? {
            return Ok(existing);
        }

        periods::ensure_open(posting.business_unit_id, posting.date).await?;

        write(&posting, EntryStatus::Posted).await
    }))
    .await
}

/// Saves an entry without posting it, for manual journals waiting on review or approval.
pub async fn draft(posting: Posting) -> laravel::Result<JournalEntry> {
    posting.check_balanced()?;

    db::transaction(async |_| {
        periods::ensure_open(posting.business_unit_id, posting.date).await?;

        write(&posting, EntryStatus::Draft).await
    })
    .await
}

/// Posts a draft entry once it has been approved.
pub async fn publish(mut entry: JournalEntry) -> laravel::Result<JournalEntry> {
    if entry.is_posted() {
        return Err(LedgerError::AlreadyPosted.into());
    }

    db::transaction(async |_| {
        periods::ensure_open(entry.business_unit_id, entry.entry_date).await?;

        let number = numbering::next(entry.business_unit_id, "JV").await?;

        update!(entry {
            status: EntryStatus::Posted,
            number,
            posted_at: laravel::now(),
        })
        .await?;

        Ok(entry)
    })
    .await
}

/// Posts the mirror image of a posted entry, dated `date`. Reversing twice returns the first reversal.
pub async fn reverse(entry: &JournalEntry, date: Date, memo: &str) -> laravel::Result<JournalEntry> {
    if !entry.is_posted() {
        return Err(LedgerError::NotPosted.into());
    }

    let lines = entry.lines().get().await?;

    let mut posting = Posting::new(entry.business_unit_id, entry.location_id, date, "reversal", memo)
        .source_id(entry.id)
        .basis(entry.basis)
        .lines(lines.iter().map(|line| line_from(line).reversed()));
    posting.created_by_id = entry.created_by_id;

    let reversal = post(posting).await?;

    if reversal.reversal_of_id.is_none() {
        let mut reversal = reversal;
        update!(reversal {
            reversal_of_id: entry.id
        })
        .await?;
        return Ok(reversal);
    }

    Ok(reversal)
}

async fn existing_entry(posting: &Posting) -> laravel::Result<Option<JournalEntry>> {
    let Some(source_id) = posting.source_id else {
        return Ok(None);
    };

    JournalEntry::query()
        .filter(JournalEntry::source_type.eq(&posting.source_type))
        .filter(JournalEntry::source_id.eq(source_id))
        .filter(JournalEntry::basis.eq(posting.basis))
        .first()
        .await
}

async fn write(posting: &Posting, status: EntryStatus) -> laravel::Result<JournalEntry> {
    ensure_location(posting.location_id).await?;
    for line in &posting.lines {
        if let Some(location_id) = line.location_id {
            ensure_location(location_id).await?;
        }
    }

    let accounts = resolve_accounts(posting).await?;

    let number = match status {
        EntryStatus::Posted => Some(numbering::next(posting.business_unit_id, "JV").await?),
        EntryStatus::Draft => None,
    };
    let posted_at = (status == EntryStatus::Posted).then(laravel::now);

    let entry = create!(JournalEntry {
        business_unit_id: posting.business_unit_id,
        location_id: posting.location_id,
        number,
        entry_date: posting.date,
        basis: posting.basis,
        status,
        memo: &posting.memo,
        source_type: &posting.source_type,
        source_id: posting.source_id,
        posted_at,
        created_by_id: posting.created_by_id,
    })
    .await?;

    let rows = posting.lines.iter().map(|line| {
        row!(JournalLine {
            journal_entry_id: entry.id,
            account_id: accounts[&line.account],
            location_id: line.location_id.unwrap_or(posting.location_id),
            cost_centre_id: line.cost_centre_id,
            counterparty_unit_id: line.counterparty_unit_id,
            debit_cents: line.debit_cents,
            credit_cents: line.credit_cents,
            description: line.description.clone(),
            currency: line
                .foreign
                .as_ref()
                .map_or_else(|| "LKR".to_owned(), |foreign| foreign.currency.clone()),
            foreign_amount_cents: line.foreign.as_ref().map(|foreign| foreign.amount_cents),
            exchange_rate: line.foreign.as_ref().map(|foreign| foreign.rate.clone()),
        })
    });

    JournalLine::insert(rows).await?;

    Ok(entry)
}

async fn ensure_location(location_id: u64) -> laravel::Result<()> {
    if Location::find(location_id).await?.is_none() {
        return Err(LedgerError::UnknownLocation(location_id).into());
    }

    Ok(())
}

async fn resolve_accounts(posting: &Posting) -> laravel::Result<HashMap<AccountRef, u64>> {
    let mut resolved = HashMap::new();

    for line in &posting.lines {
        if resolved.contains_key(&line.account) {
            continue;
        }

        let account_id = match &line.account {
            AccountRef::Id(id) => *id,
            AccountRef::Key(key) => mapped_account(key, posting.business_unit_id).await?,
        };

        let usable = Account::find(account_id)
            .await?
            .is_some_and(|account| account.is_usable_by(posting.business_unit_id));

        if !usable {
            return Err(LedgerError::UnusableAccount(account_id).into());
        }

        resolved.insert(line.account.clone(), account_id);
    }

    Ok(resolved)
}

/// The account a symbolic key resolves to for a unit. A unit-specific mapping wins over the
/// shared mapping with no unit.
pub async fn account_for(key: &str, business_unit_id: u64) -> laravel::Result<u64> {
    mapped_account(key, business_unit_id).await
}

async fn mapped_account(key: &str, business_unit_id: u64) -> laravel::Result<u64> {
    let mapping = AccountMapping::query()
        .filter(AccountMapping::key.eq(key))
        .filter(AccountMapping::business_unit_id.eq(business_unit_id) | AccountMapping::business_unit_id.is_null())
        .order_by(AccountMapping::business_unit_id.asc())
        .first()
        .await?;

    mapping.map(|mapping| mapping.account_id).ok_or_else(|| {
        LedgerError::UnmappedKey {
            key: key.to_owned(),
            business_unit_id,
        }
        .into()
    })
}

fn line_from(line: &JournalLine) -> Line {
    Line {
        account: AccountRef::Id(line.account_id),
        debit_cents: line.debit_cents,
        credit_cents: line.credit_cents,
        location_id: Some(line.location_id),
        cost_centre_id: line.cost_centre_id,
        counterparty_unit_id: line.counterparty_unit_id,
        description: line.description.clone(),
        foreign: line.foreign_amount_cents.map(|amount_cents| ForeignAmount {
            currency: line.currency.clone(),
            amount_cents,
            rate: line.exchange_rate.clone().unwrap_or_default(),
        }),
    }
}
