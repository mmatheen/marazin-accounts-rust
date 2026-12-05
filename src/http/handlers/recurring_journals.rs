use laravel::model::update;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::access::{self, UnitAccess};
use crate::actions::ledger::{self, RecurringDraft};
use crate::models::{
    Account, Action, Basis, BusinessUnit, CostCentre, Frequency, JournalTemplateLine, Location, Module,
    RecurringJournal, RecurringJournalStatus, User,
};

#[laravel::input]
#[validate(authenticated)]
pub struct NewRecurringJournal {
    #[validate(required, exists(BusinessUnit::id))]
    business_unit_id: u64,
    #[validate(required, exists(Location::id))]
    location_id: u64,
    #[validate(required, max_length(255))]
    memo: String,
    basis: Option<Basis>,
    frequency: Frequency,
    #[validate(required)]
    starts_on: Date,
    #[validate(after_or_equal(starts_on))]
    ends_on: Option<Date>,
    #[validate(required, min_items(2), max_items(100))]
    lines: Vec<TemplateLineFields>,
}

#[laravel::input]
pub struct TemplateLineFields {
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

#[laravel::input]
#[validate(authenticated)]
pub struct EditRecurringJournal {
    status: RecurringJournalStatus,
}

#[derive(serde::Serialize)]
pub struct Created {
    recurring_journal: RecurringJournal,
    approval_request_id: u64,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<RecurringJournal>>> {
    let units = access::units_for(&user, Module::Ledger, Action::View).await?;
    laravel::abort_if(units.is_empty(), 403)?;

    let mut query = RecurringJournal::query().order_by(RecurringJournal::next_run_on);
    if let UnitAccess::Only(ids) = units {
        query = query.filter(RecurringJournal::business_unit_id.is_in(ids));
    }

    Ok(Json(query.get().await?))
}

/// Saves the template and sends it once for manual-journal approval.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewRecurringJournal>,
) -> laravel::Result<(StatusCode, Json<Created>)> {
    access::authorize(&user, Module::Ledger, Action::Create, Some(input.business_unit_id)).await?;

    let (journal, request) = Box::pin(ledger::create_recurring(
        &user,
        RecurringDraft {
            business_unit_id: input.business_unit_id,
            location_id: input.location_id,
            memo: input.memo,
            basis: input.basis.unwrap_or(Basis::Both),
            frequency: input.frequency,
            starts_on: input.starts_on,
            ends_on: input.ends_on,
            lines: input
                .lines
                .into_iter()
                .map(|line| JournalTemplateLine {
                    account_id: line.account_id,
                    debit_cents: line.debit_cents,
                    credit_cents: line.credit_cents,
                    cost_centre_id: line.cost_centre_id,
                    description: line.description,
                })
                .collect(),
        },
    ))
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(Created {
            recurring_journal: journal.fresh().await?.unwrap_or(journal),
            approval_request_id: request.id,
        }),
    ))
}

/// Pauses, resumes or ends an approved recurring journal.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut recurring_journal: RecurringJournal,
    Valid(input): Valid<EditRecurringJournal>,
) -> laravel::Result<Json<RecurringJournal>> {
    access::authorize(
        &user,
        Module::Ledger,
        Action::Edit,
        Some(recurring_journal.business_unit_id),
    )
    .await?;

    let allowed = matches!(
        (recurring_journal.status, input.status),
        (
            RecurringJournalStatus::Active,
            RecurringJournalStatus::Paused | RecurringJournalStatus::Ended
        ) | (
            RecurringJournalStatus::Paused,
            RecurringJournalStatus::Active | RecurringJournalStatus::Ended
        )
    );
    if !allowed {
        invalid!(status => "Only an approved journal can be paused, resumed or ended.");
    }

    update!(recurring_journal { status: input.status }).await?;

    Ok(Json(recurring_journal))
}
