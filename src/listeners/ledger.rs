use laravel::db;
use laravel::event::{Event, listener};
use laravel::model::update;
use laravel::time::civil::Date;

use crate::actions::ledger;
use crate::audit::{self, Entry};
use crate::events::{ApprovalGranted, ApprovalRejected};
use crate::models::{ApprovalRequest, JournalEntry, LedgerPeriod, RecurringJournal, RecurringJournalStatus, User};

/// Carries out ledger work once its approval is granted: posting a manual journal, reversing a
/// posted entry, or re-opening a closed month.
#[listener]
pub async fn apply_approved_ledger_request(event: Event<ApprovalGranted>) -> laravel::Result<()> {
    let request = ApprovalRequest::find_or_fail(event.approval_request_id).await?;
    let Some(subject_id) = request.subject_id else {
        return Ok(());
    };
    let requester = User::find(request.requested_by).await?;

    Box::pin(db::transaction(async |_| match request.subject_type.as_str() {
        "journal_entry" => {
            let entry = ledger::publish(JournalEntry::find_or_fail(subject_id).await?).await?;

            audit::record(
                requester.as_ref(),
                Entry::new("journal_entry.posted", "journal_entry", entry.id)
                    .unit(entry.business_unit_id)
                    .after(&entry),
            )
            .await
            .map(drop)
        }
        "journal_entry_reversal" => {
            let original = JournalEntry::find_or_fail(subject_id).await?;
            let date: Date = serde_json::from_value(request.payload["entry_date"].clone())?;
            let memo = request.payload["memo"].as_str().unwrap_or("Reversal");

            let reversal = ledger::reverse(&original, date, memo).await?;

            audit::record(
                requester.as_ref(),
                Entry::new("journal_entry.reversed", "journal_entry", original.id)
                    .unit(original.business_unit_id)
                    .after(&reversal),
            )
            .await
            .map(drop)
        }
        "ledger_period" => {
            let period = LedgerPeriod::find_or_fail(subject_id).await?;
            let reopened = ledger::reopen_period(period.business_unit_id, period.starts_on).await?;

            audit::record(
                requester.as_ref(),
                Entry::new("ledger_period.reopened", "ledger_period", period.id)
                    .unit(period.business_unit_id)
                    .before(&period)
                    .after(&reopened),
            )
            .await
            .map(drop)
        }
        "recurring_journal" => {
            let mut journal = RecurringJournal::find_or_fail(subject_id).await?;
            if journal.status == RecurringJournalStatus::PendingApproval {
                update!(journal {
                    status: RecurringJournalStatus::Active
                })
                .await?;
            }
            Ok(())
        }
        _ => Ok(()),
    }))
    .await
}

#[listener]
pub async fn mark_rejected_recurring_journal(event: Event<ApprovalRejected>) -> laravel::Result<()> {
    let request = ApprovalRequest::find_or_fail(event.approval_request_id).await?;
    if let ("recurring_journal", Some(id)) = (request.subject_type.as_str(), request.subject_id) {
        let mut journal = RecurringJournal::find_or_fail(id).await?;
        if journal.status == RecurringJournalStatus::PendingApproval {
            update!(journal {
                status: RecurringJournalStatus::Rejected
            })
            .await?;
        }
    }
    Ok(())
}
