use laravel::http::UploadedFile;
use laravel::model::update;
use laravel::prelude::*;

use crate::access;
use crate::models::{Action, Bill, BillStatus, Module, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewAttachment {
    #[validate(required, mimes("pdf", "image/*"), max_kilobytes(10240))]
    attachment: UploadedFile,
}

/// Attaches the receipt or vendor bill. Required before an expense can be sent for approval.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut bill: Bill,
    Valid(input): Valid<NewAttachment>,
) -> laravel::Result<Json<Bill>> {
    access::authorize(&user, Module::Purchases, Action::Edit, Some(bill.business_unit_id)).await?;
    if !matches!(bill.status, BillStatus::Draft | BillStatus::Rejected) {
        laravel::validation::invalid!(attachment => "Attachments can only change before approval.");
    }

    let path = input.attachment.store("bills").await?;
    update!(bill {
        attachment_path: Some(path)
    })
    .await?;

    Ok(Json(bill))
}
