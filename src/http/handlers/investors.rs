use laravel::http::Created;
use laravel::model::create;
use laravel::prelude::*;

use crate::audit::{self, Entry};
use crate::models::{Investor, InvestorPolicy, User};

#[laravel::input(fills = Investor)]
#[validate(authenticated)]
pub struct NewInvestor {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(email)]
    email: Option<String>,
    #[validate(max_length(20))]
    phone: Option<String>,
    /// The login the investor uses to see their own statements.
    #[validate(exists(User::id), unique(Investor::user_id))]
    user_id: Option<u64>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<Investor>>> {
    user.authorize(InvestorPolicy::view_any, ()).await?;

    Ok(Json(Investor::query().order_by(Investor::name).get().await?))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewInvestor>,
) -> laravel::Result<Created<Investor>> {
    user.authorize(InvestorPolicy::create, ()).await?;

    let investor = create!(Investor { ..input }).await?;
    audit::record(
        Some(&user),
        Entry::new("investor.created", "investor", investor.id).after(&investor),
    )
    .await?;

    Ok(Created(investor))
}

pub async fn show(Authenticated(user): Authenticated<User>, investor: Investor) -> laravel::Result<Json<Investor>> {
    user.authorize(InvestorPolicy::view, &investor).await?;

    Ok(Json(investor))
}
