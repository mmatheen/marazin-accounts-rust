use laravel::db;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::access;
use crate::actions::purchases;
use crate::audit::{self, Entry};
use crate::models::{Action, Bill, Module, User, VendorCredit};

#[laravel::input]
#[validate(authenticated)]
pub struct NewVendorCredit {
    #[validate(required, min_value(1))]
    amount_cents: i64,
    #[validate(required)]
    issued_on: Date,
    #[validate(required, max_length(2000))]
    reason: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    bill: Bill,
    Valid(input): Valid<NewVendorCredit>,
) -> laravel::Result<(StatusCode, Json<VendorCredit>)> {
    access::authorize(&user, Module::Purchases, Action::Create, Some(bill.business_unit_id)).await?;

    let credit = db::transaction(async |_| {
        let credit = Box::pin(purchases::credit_bill(
            bill.clone(),
            input.amount_cents,
            input.issued_on,
            &input.reason,
            Some(user.id),
        ))
        .await?;

        audit::record(
            Some(&user),
            Entry::new("vendor_credit.recorded", "vendor_credit", credit.id)
                .unit(bill.business_unit_id)
                .after(&credit),
        )
        .await?;

        Ok(credit)
    })
    .await?;

    Ok((StatusCode::CREATED, Json(credit)))
}
