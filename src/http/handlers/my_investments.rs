use laravel::prelude::*;

use crate::models::{Investor, InvestorAgreement, User};

/// The investor portal's landing list: only the signed-in investor's own agreements.
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<InvestorAgreement>>> {
    let Some(investor) = Investor::for_user(&user).await? else {
        laravel::abort!(404);
    };

    Ok(Json(
        investor
            .agreements()
            .order_by(InvestorAgreement::starts_on)
            .get()
            .await?,
    ))
}
