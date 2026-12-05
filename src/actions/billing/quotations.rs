use laravel::db;
use laravel::model::{create, row, update};
use laravel::time::civil::Date;

use super::invoices::{InvoiceDraft, LineInput, create_invoice};
use super::{BillingError, line_amount, rupees_of};
use crate::actions::{ledger, numbering};
use crate::approvals::{self, NewApproval};
use crate::models::{
    ApprovalRequest, Invoice, InvoiceType, Project, Quotation, QuotationLine, QuotationStatus, TransactionType, User,
};

#[derive(Clone, Debug)]
pub struct QuotationDraft {
    pub business_unit_id: u64,
    pub client_id: u64,
    pub issued_on: Date,
    pub valid_until: Option<Date>,
    pub project_name: Option<String>,
    pub notes: Option<String>,
    pub discount_cents: i64,
    pub lines: Vec<LineInput>,
    pub created_by_id: Option<u64>,
}

pub async fn create_quotation(draft: QuotationDraft) -> laravel::Result<Quotation> {
    let subtotal: i64 = draft
        .lines
        .iter()
        .map(|line| line_amount(&line.quantity, line.unit_price_cents))
        .sum();

    db::transaction(async |_| {
        let number = numbering::next(draft.business_unit_id, "QT").await?;
        let quotation = create!(Quotation {
            business_unit_id: draft.business_unit_id,
            client_id: draft.client_id,
            number,
            issued_on: draft.issued_on,
            valid_until: draft.valid_until,
            status: QuotationStatus::Draft,
            project_name: draft.project_name.clone(),
            notes: draft.notes.clone(),
            discount_cents: draft.discount_cents,
            total_cents: subtotal - draft.discount_cents,
            created_by_id: draft.created_by_id,
        })
        .await?;

        QuotationLine::insert(draft.lines.iter().map(|line| {
            row!(QuotationLine {
                quotation_id: quotation.id,
                description: &line.description,
                quantity: &line.quantity,
                unit_price_cents: line.unit_price_cents,
                amount_cents: line_amount(&line.quantity, line.unit_price_cents),
            })
        }))
        .await?;

        Ok(quotation)
    })
    .await
}

/// Sends a quotation for approval before it may go to the client.
pub async fn submit(requester: &User, mut quotation: Quotation) -> laravel::Result<ApprovalRequest> {
    if !matches!(quotation.status, QuotationStatus::Draft | QuotationStatus::Rejected) {
        return Err(BillingError::QuotationNotDraft.into());
    }

    db::transaction(async |_| {
        update!(quotation {
            status: QuotationStatus::PendingApproval
        })
        .await?;

        approvals::submit(
            requester,
            NewApproval {
                transaction_type: TransactionType::Quotation,
                business_unit_id: quotation.business_unit_id,
                amount: rupees_of(quotation.total_cents),
                subject_type: "quotation".into(),
                subject_id: Some(quotation.id),
                summary: format!("Quotation {}", quotation.number),
                payload: serde_json::json!({ "total_cents": quotation.total_cents }),
            },
        )
        .await
    })
    .await
}

/// Turns an approved quotation into a draft invoice and, when it names one, a project with its
/// own cost centre.
pub async fn convert(
    mut quotation: Quotation,
    location_id: u64,
    issued_on: Date,
    created_by_id: Option<u64>,
) -> laravel::Result<Invoice> {
    if quotation.status != QuotationStatus::Approved {
        return Err(BillingError::QuotationNotApproved.into());
    }

    db::transaction(async |_| {
        let project_id = match &quotation.project_name {
            Some(name) => {
                let project = create!(Project {
                    business_unit_id: quotation.business_unit_id,
                    client_id: quotation.client_id,
                    name,
                })
                .await?;
                let centre = ledger::cost_centre_for(quotation.business_unit_id, "project", project.id, name).await?;
                let mut project = project;
                update!(project {
                    cost_centre_id: centre.id
                })
                .await?;
                Some(project.id)
            }
            None => None,
        };

        let lines = quotation.lines().get().await?;
        let invoice = Box::pin(create_invoice(InvoiceDraft {
            business_unit_id: quotation.business_unit_id,
            location_id,
            client_id: quotation.client_id,
            project_id,
            invoice_type: InvoiceType::Milestone,
            issued_on,
            due_on: None,
            discount_cents: quotation.discount_cents,
            notes: quotation.notes.clone(),
            lines: lines
                .into_iter()
                .map(|line| LineInput {
                    description: line.description,
                    quantity: line.quantity,
                    unit_price_cents: line.unit_price_cents,
                    account_id: None,
                })
                .collect(),
            quotation_id: Some(quotation.id),
            recurring_invoice_id: None,
            created_by_id,
        }))
        .await?;

        update!(quotation {
            status: QuotationStatus::Converted
        })
        .await?;

        Ok(invoice)
    })
    .await
}
