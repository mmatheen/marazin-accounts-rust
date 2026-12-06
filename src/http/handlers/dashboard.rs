use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::approvals;
use crate::http::handlers::owner_dashboard;
use crate::models::User;

/// The web home page: month to date per unit, cash and receivables, and what waits for the user's approval.
#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let dashboard = owner_dashboard::for_user(&user).await?;
    let approvals = approvals::awaiting(&user).await?;
    Ok(inertia::render(
        "Dashboard",
        props! { "name" => &user.name, dashboard, approvals },
    ))
}
