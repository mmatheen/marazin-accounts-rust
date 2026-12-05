use laravel::prelude::*;

use crate::access;
use crate::actions::billing;
use crate::models::{Action, ApprovalRequest, Module, Quotation, User};

/// Sends a quotation for approval before it goes to the client.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    quotation: Quotation,
) -> laravel::Result<(StatusCode, Json<ApprovalRequest>)> {
    access::authorize(&user, Module::Billing, Action::Create, Some(quotation.business_unit_id)).await?;

    let request = Box::pin(billing::submit(&user, quotation)).await?;

    Ok((StatusCode::CREATED, Json(request)))
}
