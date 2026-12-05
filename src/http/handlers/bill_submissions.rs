use laravel::prelude::*;

use crate::access;
use crate::actions::purchases;
use crate::models::{Action, ApprovalRequest, Bill, Module, User};

/// Sends a bill or expense for approval; with no rule for its amount it posts straight away.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    bill: Bill,
) -> laravel::Result<(StatusCode, Json<ApprovalRequest>)> {
    access::authorize(&user, Module::Purchases, Action::Create, Some(bill.business_unit_id)).await?;

    let request = Box::pin(purchases::submit(&user, bill)).await?;

    Ok((StatusCode::CREATED, Json(request)))
}
