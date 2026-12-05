use laravel::db;
use laravel::model::create;
use laravel::time::civil::Date;

use super::{BankingError, book_balance};
use crate::actions::ledger::{self, Line, Posting};
use crate::actions::numbering;
use crate::models::{Basis, MoneyAccount, MoneyAccountKind, PettyCashCount, PettyCashVoucher};

#[derive(Clone, Debug)]
pub struct NewVoucher {
    pub location_id: u64,
    pub spent_on: Date,
    pub account_id: u64,
    pub cost_centre_id: Option<u64>,
    pub description: String,
    pub paid_to: Option<String>,
    pub amount_cents: i64,
    pub attachment_path: Option<String>,
    pub created_by_id: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct PettyCount {
    pub location_id: u64,
    pub counted_on: Date,
    pub counted_cents: i64,
    pub notes: Option<String>,
    pub counted_by_id: Option<u64>,
}

/// Pays a small expense out of a petty cash box (both bases).
pub async fn record_voucher(petty: &MoneyAccount, new: NewVoucher) -> laravel::Result<PettyCashVoucher> {
    if petty.kind != MoneyAccountKind::PettyCash {
        return Err(BankingError::NotPettyCash.into());
    }

    db::transaction(async |_| {
        let available = book_balance(petty, new.spent_on).await?;
        if new.amount_cents > available {
            return Err(BankingError::NotEnoughCash(available).into());
        }

        let number = numbering::next(petty.business_unit_id, "PCV").await?;
        let voucher = create!(PettyCashVoucher {
            money_account_id: petty.id,
            location_id: new.location_id,
            number: &number,
            spent_on: new.spent_on,
            account_id: new.account_id,
            cost_centre_id: new.cost_centre_id,
            description: &new.description,
            paid_to: new.paid_to.clone(),
            amount_cents: new.amount_cents,
            attachment_path: new.attachment_path.clone(),
            created_by_id: new.created_by_id,
        })
        .await?;

        let mut posting = Posting::new(
            petty.business_unit_id,
            new.location_id,
            new.spent_on,
            "petty_cash_voucher",
            format!("{number} {}", new.description),
        )
        .source_id(voucher.id)
        .basis(Basis::Both)
        .line(Line::debit(new.account_id, new.amount_cents).cost_centre(new.cost_centre_id))
        .line(Line::credit(petty.account_id, new.amount_cents));
        posting.created_by_id = new.created_by_id;
        ledger::post(posting).await?;

        Ok(voucher)
    })
    .await
}

/// Records a cash count; any shortage or overage is written off to cash over and short.
pub async fn count_petty_cash(petty: &MoneyAccount, count: PettyCount) -> laravel::Result<PettyCashCount> {
    if petty.kind != MoneyAccountKind::PettyCash {
        return Err(BankingError::NotPettyCash.into());
    }

    db::transaction(async |_| {
        let book_cents = book_balance(petty, count.counted_on).await?;
        let difference_cents = count.counted_cents - book_cents;
        let record = create!(PettyCashCount {
            money_account_id: petty.id,
            location_id: count.location_id,
            counted_on: count.counted_on,
            counted_cents: count.counted_cents,
            book_cents,
            difference_cents,
            notes: count.notes.clone(),
            counted_by_id: count.counted_by_id,
        })
        .await?;

        if difference_cents != 0 {
            let posting = Posting::new(
                petty.business_unit_id,
                count.location_id,
                count.counted_on,
                "petty_cash_count",
                format!("Cash count of {}", petty.name),
            )
            .source_id(record.id)
            .basis(Basis::Both);
            let posting = if difference_cents < 0 {
                posting
                    .line(Line::debit("banking.cash_over_short", -difference_cents))
                    .line(Line::credit(petty.account_id, -difference_cents))
            } else {
                posting
                    .line(Line::debit(petty.account_id, difference_cents))
                    .line(Line::credit("banking.cash_over_short", difference_cents))
            };
            ledger::post(posting).await?;
        }

        Ok(record)
    })
    .await
}
