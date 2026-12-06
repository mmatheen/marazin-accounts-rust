use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::payroll::approval_chains::{self as api, EditChain};
use crate::models::User;

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let Json(chains) = api::index(Authenticated(user)).await?;
    Ok(inertia::render(
        "Payroll/Settings/ApprovalRules",
        props! { chains => chains.chains, roles => chains.roles },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    transaction_type: Params<String>,
    input: Valid<EditChain>,
) -> laravel::Result<Redirect> {
    let _ = api::update(user, transaction_type, input).await?;
    inertia::flash(
        "toast",
        "Approval rule saved. Requests already waiting keep their old approvers.",
    )?;
    Ok(Redirect::back())
}
