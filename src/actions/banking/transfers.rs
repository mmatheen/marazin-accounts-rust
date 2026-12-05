use laravel::db;
use laravel::model::{create, update};
use laravel::time::civil::Date;

use super::{BankingError, book_balance};
use crate::actions::billing::rupees_of;
use crate::actions::ledger::{self, Line, Posting};
use crate::approvals::{self, NewApproval};
use crate::models::{
    ApprovalRequest, Basis, FundTransfer, MoneyAccount, MoneyAccountKind, TransactionType, TransferStatus, User,
};

#[derive(Clone, Debug)]
pub struct NewTransfer {
    pub from_money_account_id: u64,
    pub to_money_account_id: u64,
    pub location_id: u64,
    pub transferred_on: Date,
    pub amount_cents: i64,
    pub reference: Option<String>,
    pub memo: Option<String>,
}

/// Records a transfer between own accounts (or between units) and sends it for FundTransfer
/// approval. It posts when approved; with no rule for the amount, straight away.
pub async fn request_transfer(requester: &User, new: NewTransfer) -> laravel::Result<(FundTransfer, ApprovalRequest)> {
    let from = MoneyAccount::find_or_fail(new.from_money_account_id).await?;
    let to = MoneyAccount::find_or_fail(new.to_money_account_id).await?;
    if from.id == to.id || !from.is_active || !to.is_active || new.amount_cents <= 0 {
        return Err(BankingError::BadTransfer.into());
    }
    if from.currency != to.currency {
        return Err(BankingError::CurrencyMismatch.into());
    }

    db::transaction(async |_| {
        let transfer = create!(FundTransfer {
            from_money_account_id: from.id,
            to_money_account_id: to.id,
            location_id: new.location_id,
            transferred_on: new.transferred_on,
            amount_cents: new.amount_cents,
            reference: new.reference.clone(),
            memo: new.memo.clone(),
            status: TransferStatus::PendingApproval,
            created_by_id: Some(requester.id),
        })
        .await?;

        let request = approvals::submit(
            requester,
            NewApproval {
                transaction_type: TransactionType::FundTransfer,
                business_unit_id: from.business_unit_id,
                amount: rupees_of(new.amount_cents),
                subject_type: "fund_transfer".into(),
                subject_id: Some(transfer.id),
                summary: format!("Transfer from {} to {}", from.name, to.name),
                payload: serde_json::json!({
                    "from": from.id,
                    "to": to.id,
                    "amount_cents": new.amount_cents,
                    "between_units": from.business_unit_id != to.business_unit_id,
                }),
            },
        )
        .await?;

        Ok((transfer, request))
    })
    .await
}

/// Tops a petty cash box back up to its float from a bank account, as a transfer.
pub async fn request_top_up(
    requester: &User,
    petty: &MoneyAccount,
    from_money_account_id: u64,
    location_id: u64,
    on: Date,
) -> laravel::Result<(FundTransfer, ApprovalRequest)> {
    if petty.kind != MoneyAccountKind::PettyCash {
        return Err(BankingError::NotPettyCash.into());
    }
    let needed = petty.float_cents - book_balance(petty, on).await?;
    if needed <= 0 {
        return Err(BankingError::NoTopUpNeeded.into());
    }

    request_transfer(
        requester,
        NewTransfer {
            from_money_account_id,
            to_money_account_id: petty.id,
            location_id,
            transferred_on: on,
            amount_cents: needed,
            reference: None,
            memo: Some(format!("Top-up of {}", petty.name)),
        },
    )
    .await
}

/// Posts an approved transfer. Between units, each unit's books carry its side against
/// due from / due to the other unit.
pub async fn complete_transfer(mut transfer: FundTransfer) -> laravel::Result<FundTransfer> {
    if transfer.status != TransferStatus::PendingApproval {
        return Ok(transfer);
    }
    let from = MoneyAccount::find_or_fail(transfer.from_money_account_id).await?;
    let to = MoneyAccount::find_or_fail(transfer.to_money_account_id).await?;
    let memo = transfer
        .memo
        .clone()
        .unwrap_or_else(|| format!("Transfer from {} to {}", from.name, to.name));
    let cents = transfer.amount_cents;
    let (id, location_id, on, created_by_id) = (
        transfer.id,
        transfer.location_id,
        transfer.transferred_on,
        transfer.created_by_id,
    );
    let posting = |unit: u64, source: &str| {
        let mut posting = Posting::new(unit, location_id, on, source, &memo)
            .source_id(id)
            .basis(Basis::Both);
        posting.created_by_id = created_by_id;
        posting
    };

    db::transaction(async |_| {
        if from.business_unit_id == to.business_unit_id {
            ledger::post(
                posting(from.business_unit_id, "fund_transfer")
                    .line(Line::debit(to.account_id, cents))
                    .line(Line::credit(from.account_id, cents)),
            )
            .await?;
        } else {
            ledger::post(
                posting(from.business_unit_id, "fund_transfer")
                    .line(Line::debit("ledger.due_from_unit", cents).counterparty_unit(to.business_unit_id))
                    .line(Line::credit(from.account_id, cents)),
            )
            .await?;
            ledger::post(
                posting(to.business_unit_id, "fund_transfer_in")
                    .line(Line::debit(to.account_id, cents))
                    .line(Line::credit("ledger.due_to_unit", cents).counterparty_unit(from.business_unit_id)),
            )
            .await?;
        }

        update!(transfer {
            status: TransferStatus::Completed
        })
        .await?;

        Ok(transfer)
    })
    .await
}
