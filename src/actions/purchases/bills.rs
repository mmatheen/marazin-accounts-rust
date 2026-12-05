use std::collections::BTreeMap;

use laravel::db;
use laravel::model::{create, row, update};
use laravel::numeric::Decimal;
use laravel::time::ToSpan;
use laravel::time::civil::Date;

use super::PurchaseError;
use crate::actions::billing::rupees_of;
use crate::actions::ledger::{self, Line, Posting};
use crate::actions::numbering;
use crate::approvals::{self, NewApproval};
use crate::models::{ApprovalRequest, Basis, Bill, BillKind, BillLine, BillStatus, TransactionType, User, Vendor};

#[derive(Clone, Debug)]
pub struct BillLineInput {
    pub business_unit_id: Option<u64>,
    pub account_id: u64,
    pub cost_centre_id: Option<u64>,
    pub description: String,
    pub amount_cents: i64,
    pub foreign_amount_cents: Option<i64>,
}

#[derive(Clone, Debug)]
pub struct BillDraft {
    pub business_unit_id: u64,
    pub location_id: u64,
    pub vendor_id: Option<u64>,
    pub kind: BillKind,
    pub vendor_reference: Option<String>,
    pub bill_date: Date,
    pub due_on: Option<Date>,
    pub currency: String,
    pub exchange_rate: Option<Decimal>,
    pub paid_from_account_id: Option<u64>,
    pub notes: Option<String>,
    pub lines: Vec<BillLineInput>,
    pub created_by_id: Option<u64>,
}

/// Splits `total_cents` by percentages that add up to 100, giving any rounding cent to the largest share.
pub fn split_by_percent(total_cents: i64, percents: &[Decimal]) -> Result<Vec<i64>, PurchaseError> {
    let hundred = Decimal::from(100);
    if percents.iter().sum::<Decimal>() != hundred {
        return Err(PurchaseError::BadSplit);
    }

    let mut amounts: Vec<i64> = percents
        .iter()
        .map(|percent| {
            (Decimal::from(total_cents) * percent / &hundred)
                .with_scale(0)
                .to_i64()
                .unwrap_or_default()
        })
        .collect();

    let remainder = total_cents - amounts.iter().sum::<i64>();
    if let Some(index) = (0..percents.len()).max_by(|a, b| percents[*a].cmp(&percents[*b])) {
        amounts[index] += remainder;
    }

    Ok(amounts)
}

/// One share of a line charged to another unit or cost centre, by percentage or by LKR amount.
#[derive(Clone, Debug)]
pub struct LineSplit {
    pub business_unit_id: Option<u64>,
    pub cost_centre_id: Option<u64>,
    pub percent: Option<Decimal>,
    pub amount_cents: Option<i64>,
}

/// Expands a line into one line per split. Percent splits divide the LKR and foreign amounts;
/// amount splits must add up to the line's LKR amount and are only for LKR lines.
pub fn split_line(line: BillLineInput, splits: &[LineSplit]) -> Result<Vec<BillLineInput>, PurchaseError> {
    if splits.is_empty() {
        return Ok(vec![line]);
    }

    let percents: Option<Vec<Decimal>> = splits.iter().map(|split| split.percent.clone()).collect();
    let (amounts, foreign) = match percents {
        Some(percents) => {
            let amounts = split_by_percent(line.amount_cents, &percents)?;
            let foreign = match line.foreign_amount_cents {
                Some(cents) => split_by_percent(cents, &percents)?.into_iter().map(Some).collect(),
                None => vec![None; splits.len()],
            };
            (amounts, foreign)
        }
        None => {
            let amounts: Option<Vec<i64>> = splits.iter().map(|split| split.amount_cents).collect();
            let amounts = amounts.ok_or(PurchaseError::BadSplit)?;
            if line.foreign_amount_cents.is_some() || amounts.iter().sum::<i64>() != line.amount_cents {
                return Err(PurchaseError::BadSplit);
            }
            (amounts, vec![None; splits.len()])
        }
    };

    Ok(splits
        .iter()
        .zip(amounts.into_iter().zip(foreign))
        .map(|(split, (amount_cents, foreign_amount_cents))| BillLineInput {
            business_unit_id: split.business_unit_id.or(line.business_unit_id),
            cost_centre_id: split.cost_centre_id.or(line.cost_centre_id),
            amount_cents,
            foreign_amount_cents,
            ..line.clone()
        })
        .collect())
}

pub async fn create_bill(draft: BillDraft) -> laravel::Result<Bill> {
    if draft.lines.is_empty() {
        return Err(PurchaseError::NoLines.into());
    }
    if draft.kind == BillKind::Expense && draft.paid_from_account_id.is_none() {
        return Err(PurchaseError::MissingPaidFrom.into());
    }

    let credit_days = match draft.vendor_id {
        Some(vendor_id) => Vendor::find_or_fail(vendor_id).await?.credit_days,
        None => 0,
    };
    let due_on = match (draft.kind, draft.due_on) {
        (BillKind::Expense, _) => draft.bill_date,
        (BillKind::Bill, Some(due_on)) => due_on,
        (BillKind::Bill, None) => draft.bill_date.checked_add(i64::from(credit_days).days())?,
    };
    let total: i64 = draft.lines.iter().map(|line| line.amount_cents).sum();
    let foreign_total: Option<i64> = draft
        .lines
        .iter()
        .map(|line| line.foreign_amount_cents)
        .sum::<Option<i64>>()
        .filter(|_| draft.currency != "LKR");

    db::transaction(async |_| {
        let bill = create!(Bill {
            business_unit_id: draft.business_unit_id,
            location_id: draft.location_id,
            vendor_id: draft.vendor_id,
            kind: draft.kind,
            vendor_reference: draft.vendor_reference.clone(),
            bill_date: draft.bill_date,
            due_on,
            status: BillStatus::Draft,
            currency: &draft.currency,
            exchange_rate: draft.exchange_rate.clone(),
            total_cents: total,
            foreign_total_cents: foreign_total,
            paid_from_account_id: draft.paid_from_account_id,
            notes: draft.notes.clone(),
            created_by_id: draft.created_by_id,
        })
        .await?;

        BillLine::insert(draft.lines.iter().map(|line| {
            row!(BillLine {
                bill_id: bill.id,
                business_unit_id: line.business_unit_id.unwrap_or(draft.business_unit_id),
                account_id: line.account_id,
                cost_centre_id: line.cost_centre_id,
                description: &line.description,
                amount_cents: line.amount_cents,
                foreign_amount_cents: line.foreign_amount_cents,
            })
        }))
        .await?;

        Ok(bill)
    })
    .await
}

/// Sends a bill or expense for approval. Approval rules decide which amounts need sign-off;
/// with no matching rule it posts at once.
pub async fn submit(requester: &User, mut bill: Bill) -> laravel::Result<ApprovalRequest> {
    if !matches!(bill.status, BillStatus::Draft | BillStatus::Rejected) {
        return Err(PurchaseError::NotDraft.into());
    }
    if bill.kind == BillKind::Expense && bill.attachment_path.is_none() {
        return Err(PurchaseError::MissingAttachment.into());
    }

    db::transaction(async |_| {
        update!(bill {
            status: BillStatus::PendingApproval
        })
        .await?;

        approvals::submit(
            requester,
            NewApproval {
                transaction_type: TransactionType::Expense,
                business_unit_id: bill.business_unit_id,
                amount: rupees_of(bill.total_cents),
                subject_type: "bill".into(),
                subject_id: Some(bill.id),
                summary: format!(
                    "{} of {} {}",
                    if bill.kind == BillKind::Expense {
                        "Expense"
                    } else {
                        "Bill"
                    },
                    bill.currency,
                    bill.foreign_total_cents.unwrap_or(bill.total_cents) as f64 / 100.0
                ),
                payload: serde_json::json!({ "total_cents": bill.total_cents, "kind": bill.kind }),
            },
        )
        .await
    })
    .await
}

/// Posts an approved bill: a bill to payables (accrual), an expense straight against the account
/// it was paid from (both bases). Lines for another unit are charged to it through due from / due to.
pub async fn post_bill(mut bill: Bill) -> laravel::Result<Bill> {
    if bill.status != BillStatus::PendingApproval {
        return Ok(bill);
    }

    let lines = bill.lines().get().await?;

    db::transaction(async |_| {
        let kind_code = if bill.kind == BillKind::Expense { "EXP" } else { "BILL" };
        let number = numbering::next(bill.business_unit_id, kind_code).await?;
        let memo = format!(
            "{number}{}",
            bill.vendor_reference
                .as_ref()
                .map(|r| format!(" ({r})"))
                .unwrap_or_default()
        );
        let basis = if bill.kind == BillKind::Expense {
            Basis::Both
        } else {
            Basis::Accrual
        };

        let mut posting = Posting::new(bill.business_unit_id, bill.location_id, bill.bill_date, "bill", &memo)
            .source_id(bill.id)
            .basis(basis);
        posting.created_by_id = bill.created_by_id;

        let mut other_units: BTreeMap<u64, Vec<&BillLine>> = BTreeMap::new();
        for line in &lines {
            if line.business_unit_id == bill.business_unit_id {
                posting = posting.line(expense_line(&bill, line));
            } else {
                other_units.entry(line.business_unit_id).or_default().push(line);
            }
        }

        for (unit, unit_lines) in &other_units {
            let share: i64 = unit_lines.iter().map(|line| line.amount_cents).sum();
            posting = posting.line(Line::debit("ledger.due_from_unit", share).counterparty_unit(*unit));

            ledger::post(
                Posting::new(
                    *unit,
                    bill.location_id,
                    bill.bill_date,
                    "bill_split",
                    format!("{memo}, share"),
                )
                .source_id(unit_lines[0].id)
                .lines(unit_lines.iter().map(|line| expense_line(&bill, line)))
                .line(Line::credit("ledger.due_to_unit", share).counterparty_unit(bill.business_unit_id)),
            )
            .await?;
        }

        posting = match bill.paid_from_account_id {
            Some(account_id) if bill.kind == BillKind::Expense => {
                posting.line(Line::credit(account_id, bill.total_cents))
            }
            _ => posting.line(Line::credit("purchases.payables", bill.total_cents)),
        };

        let entry = ledger::post(posting).await?;

        let (status, paid_cents) = match bill.kind {
            BillKind::Expense => (BillStatus::Paid, bill.total_cents),
            BillKind::Bill => (BillStatus::Open, 0),
        };
        update!(bill {
            number,
            status,
            paid_cents,
            journal_entry_id: entry.id,
        })
        .await?;

        Ok(bill)
    })
    .await
}

fn expense_line(bill: &Bill, line: &BillLine) -> Line {
    let posted = Line::debit(line.account_id, line.amount_cents)
        .cost_centre(line.cost_centre_id)
        .description(&line.description);

    match (bill.is_foreign(), line.foreign_amount_cents, &bill.exchange_rate) {
        (true, Some(foreign), Some(rate)) => posted.foreign(&bill.currency, foreign, rate.clone()),
        _ => posted,
    }
}
