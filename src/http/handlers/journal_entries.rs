use laravel::db;
use laravel::numeric::Decimal;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::access::{self, UnitAccess};
use crate::actions::ledger::{self, Line, Posting};
use crate::approvals::{self, NewApproval};
use crate::audit::{self, Entry};
use crate::models::{
    Account, Action, Basis, BusinessUnit, CostCentre, EntryStatus, JournalEntry, Location, Module, TransactionType,
    User,
};

#[laravel::query]
#[derive(Default)]
pub struct JournalFilters {
    pub business_unit_id: Option<u64>,
    pub from: Option<Date>,
    pub to: Option<Date>,
    pub status: Option<EntryStatus>,
    pub source_type: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewJournal {
    #[validate(required, exists(BusinessUnit::id))]
    business_unit_id: u64,
    #[validate(required, exists(Location::id))]
    location_id: u64,
    #[validate(required)]
    entry_date: Date,
    #[validate(required, max_length(2000))]
    memo: String,
    basis: Option<Basis>,
    #[validate(required, min_items(2), max_items(500))]
    lines: Vec<NewJournalLine>,
}

#[laravel::input]
pub struct NewJournalLine {
    #[validate(required, exists(Account::id))]
    account_id: u64,
    #[serde(default)]
    #[validate(min_value(0))]
    debit_cents: i64,
    #[serde(default)]
    #[validate(min_value(0))]
    credit_cents: i64,
    #[validate(exists(CostCentre::id))]
    cost_centre_id: Option<u64>,
    #[validate(max_length(255))]
    description: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<JournalFilters>,
) -> laravel::Result<Json<Paginator<JournalEntry>>> {
    let units = access::units_for(&user, Module::Ledger, Action::View).await?;
    laravel::abort_if(units.is_empty(), 403)?;

    let mut query = JournalEntry::query();

    if let UnitAccess::Only(ids) = units {
        query = query.filter(JournalEntry::business_unit_id.is_in(ids));
    }
    if let Some(unit) = filters.business_unit_id {
        query = query.filter(JournalEntry::business_unit_id.eq(unit));
    }
    if let Some(from) = filters.from {
        query = query.filter(JournalEntry::entry_date.ge(from));
    }
    if let Some(to) = filters.to {
        query = query.filter(JournalEntry::entry_date.le(to));
    }
    if let Some(status) = filters.status {
        query = query.filter(JournalEntry::status.eq(status));
    }
    if let Some(source_type) = filters.source_type {
        query = query.filter(JournalEntry::source_type.eq(source_type));
    }

    let entries = query
        .order_by(JournalEntry::entry_date.desc())
        .order_by(JournalEntry::id.desc())
        .paginate(50)
        .await?;

    Ok(Json(entries))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    mut journal_entry: JournalEntry,
) -> laravel::Result<Json<JournalEntry>> {
    access::authorize(
        &user,
        Module::Ledger,
        Action::View,
        Some(journal_entry.business_unit_id),
    )
    .await?;

    journal_entry.load(JournalEntry::lines).await?;

    Ok(Json(journal_entry))
}

/// Saves a manual journal as a draft and sends it for approval. It posts when the final
/// approval level signs off, or at once when no approval rule covers it.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewJournal>,
) -> laravel::Result<(StatusCode, Json<JournalEntry>)> {
    access::authorize(&user, Module::Ledger, Action::Create, Some(input.business_unit_id)).await?;

    let posting = Posting::new(
        input.business_unit_id,
        input.location_id,
        input.entry_date,
        "manual_journal",
        &input.memo,
    )
    .basis(input.basis.unwrap_or(Basis::Both))
    .created_by(user.id)
    .lines(input.lines.iter().map(|line| {
        let mut posted = Line::debit(line.account_id, line.debit_cents).cost_centre(line.cost_centre_id);
        posted.credit_cents = line.credit_cents;
        posted.description = line.description.clone();
        posted
    }));

    let total_cents: i64 = posting.lines.iter().map(|line| line.debit_cents).sum();

    let entry = db::transaction(async |_| {
        let entry = ledger::draft(posting.clone()).await?;

        audit::record(
            Some(&user),
            Entry::new("journal_entry.drafted", "journal_entry", entry.id)
                .unit(entry.business_unit_id)
                .after(&entry),
        )
        .await?;

        approvals::submit(
            &user,
            NewApproval {
                transaction_type: TransactionType::ManualJournal,
                business_unit_id: entry.business_unit_id,
                amount: Decimal::from(total_cents) / Decimal::from(100),
                subject_type: "journal_entry".into(),
                subject_id: Some(entry.id),
                summary: format!("Manual journal: {}", entry.memo),
                payload: serde_json::json!({ "entry_date": entry.entry_date, "total_cents": total_cents }),
            },
        )
        .await?;

        Ok(entry)
    })
    .await?;

    let mut entry = entry.fresh().await?.or_abort(404)?;
    entry.load(JournalEntry::lines).await?;

    Ok((StatusCode::CREATED, Json(entry)))
}
