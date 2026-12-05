use laravel::db;
use laravel::model::{create, update};
use laravel::time::ToSpan;
use laravel::time::civil::Date;

use super::{Line, Posting, post};
use crate::approvals::{self, NewApproval};
use crate::models::{
    ApprovalRequest, Basis, Frequency, JournalEntry, JournalTemplateLine, RecurringJournal, RecurringJournalStatus,
    TransactionType, User,
};

#[derive(Clone, Debug)]
pub struct RecurringDraft {
    pub business_unit_id: u64,
    pub location_id: u64,
    pub memo: String,
    pub basis: Basis,
    pub frequency: Frequency,
    pub starts_on: Date,
    pub ends_on: Option<Date>,
    pub lines: Vec<JournalTemplateLine>,
}

fn posting_for(journal: &RecurringJournal, run_on: Date) -> Posting {
    let mut posting = Posting::new(
        journal.business_unit_id,
        journal.location_id,
        run_on,
        "recurring_journal",
        format!("{} ({run_on})", journal.memo),
    )
    .basis(journal.basis)
    .lines(journal.lines.0.iter().map(|line| {
        let mut posted = Line::debit(line.account_id, line.debit_cents).cost_centre(line.cost_centre_id);
        posted.credit_cents = line.credit_cents;
        posted.description = line.description.clone();
        posted
    }));
    posting.created_by_id = journal.created_by_id;
    posting
}

/// Saves a recurring journal and sends it once for ManualJournal approval; after that every run
/// posts without asking again. The template is checked for balance before it is saved.
pub async fn create_recurring(
    requester: &User,
    draft: RecurringDraft,
) -> laravel::Result<(RecurringJournal, ApprovalRequest)> {
    db::transaction(async |_| {
        let journal = create!(RecurringJournal {
            business_unit_id: draft.business_unit_id,
            location_id: draft.location_id,
            memo: &draft.memo,
            basis: draft.basis,
            frequency: draft.frequency,
            next_run_on: draft.starts_on,
            ends_on: draft.ends_on,
            lines: db::Json(draft.lines.clone()),
            status: RecurringJournalStatus::PendingApproval,
            created_by_id: Some(requester.id),
        })
        .await?;

        let posting = posting_for(&journal, draft.starts_on);
        posting.check_balanced()?;
        let per_run: i64 = posting.lines.iter().map(|line| line.debit_cents).sum();

        let request = approvals::submit(
            requester,
            NewApproval {
                transaction_type: TransactionType::ManualJournal,
                business_unit_id: journal.business_unit_id,
                amount: crate::actions::billing::rupees_of(per_run),
                subject_type: "recurring_journal".into(),
                subject_id: Some(journal.id),
                summary: format!("Recurring journal ({:?}): {}", journal.frequency, journal.memo),
                payload: serde_json::json!({ "per_run_cents": per_run, "starts_on": draft.starts_on }),
            },
        )
        .await?;

        Ok((journal, request))
    })
    .await
}

/// Posts every active recurring journal due on or before `today`, catching up missed runs.
pub async fn run_due_journals(today: Date) -> laravel::Result<Vec<JournalEntry>> {
    let due = RecurringJournal::query()
        .filter(RecurringJournal::status.eq(RecurringJournalStatus::Active))
        .filter(RecurringJournal::next_run_on.le(today))
        .get()
        .await?;

    let mut entries = Vec::new();
    for mut journal in due {
        while journal.status == RecurringJournalStatus::Active && journal.next_run_on <= today {
            let run_on = journal.next_run_on;
            if journal.ends_on.is_some_and(|ends_on| run_on > ends_on) {
                update!(journal {
                    status: RecurringJournalStatus::Ended
                })
                .await?;
                break;
            }

            let entry = Box::pin(post(posting_for(&journal, run_on))).await?;
            entries.push(entry);

            let next_run_on = run_on.checked_add(journal.frequency.months().months())?;
            update!(journal { next_run_on }).await?;
        }
    }

    Ok(entries)
}
