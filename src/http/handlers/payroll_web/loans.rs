use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::{people, units};
use crate::http::handlers::payroll::staff_loans::{self as api, EditLoan, LoanFilters, NewLoan};
use crate::models::User;
use crate::models::payroll::StaffLoan;

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<LoanFilters>,
) -> laravel::Result<Page> {
    let Json(loans) = api::index(Authenticated(user.clone()), Query(filters)).await?;
    Ok(inertia::render(
        "Payroll/Loans/Index",
        props! { loans, people => people(&user).await?, units => units().await? },
    ))
}

pub async fn store(user: Authenticated<User>, input: Valid<NewLoan>) -> laravel::Result<Redirect> {
    let _ = api::store(user, input).await?;
    inertia::flash("toast", "Loan saved.")?;
    Ok(Redirect::back())
}

pub async fn update(
    user: Authenticated<User>,
    staff_loan: StaffLoan,
    input: Valid<EditLoan>,
) -> laravel::Result<Redirect> {
    let _ = api::update(user, staff_loan, input).await?;
    inertia::flash("toast", "Loan updated.")?;
    Ok(Redirect::back())
}
