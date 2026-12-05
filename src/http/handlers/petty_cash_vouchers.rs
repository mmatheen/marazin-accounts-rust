use laravel::db;
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::access;
use crate::actions::banking::{self, NewVoucher};
use crate::audit::{self, Entry};
use crate::models::{Account, Action, CostCentre, Location, Module, MoneyAccount, PettyCashVoucher, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewPettyCashVoucher {
    #[validate(required, exists(Location::id))]
    location_id: u64,
    #[validate(required)]
    spent_on: Date,
    #[validate(required, exists(Account::id))]
    account_id: u64,
    #[validate(exists(CostCentre::id))]
    cost_centre_id: Option<u64>,
    #[validate(required, max_length(255))]
    description: String,
    #[validate(max_length(255))]
    paid_to: Option<String>,
    #[validate(required, min_value(1))]
    amount_cents: i64,
    #[validate(mimes("pdf", "image/*"), max_kilobytes(10240))]
    receipt: Option<UploadedFile>,
}

/// Records a voucher paid from a petty cash box. Send it as a multipart form to attach the receipt.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    money_account: MoneyAccount,
    Valid(input): Valid<NewPettyCashVoucher>,
) -> laravel::Result<(StatusCode, Json<PettyCashVoucher>)> {
    access::authorize(
        &user,
        Module::Banking,
        Action::Create,
        Some(money_account.business_unit_id),
    )
    .await?;

    let attachment_path = match &input.receipt {
        Some(file) => Some(file.store("petty-cash").await?),
        None => None,
    };

    let voucher = db::transaction(async |_| {
        let voucher = Box::pin(banking::record_voucher(
            &money_account,
            NewVoucher {
                location_id: input.location_id,
                spent_on: input.spent_on,
                account_id: input.account_id,
                cost_centre_id: input.cost_centre_id,
                description: input.description.clone(),
                paid_to: input.paid_to.clone(),
                amount_cents: input.amount_cents,
                attachment_path: attachment_path.clone(),
                created_by_id: Some(user.id),
            },
        ))
        .await?;

        audit::record(
            Some(&user),
            Entry::new("petty_cash_voucher.recorded", "petty_cash_voucher", voucher.id)
                .unit(money_account.business_unit_id)
                .after(&voucher),
        )
        .await?;

        Ok(voucher)
    })
    .await?;

    Ok((StatusCode::CREATED, Json(voucher)))
}
