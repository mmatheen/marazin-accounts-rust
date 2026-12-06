use laravel::http::Created;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::investor_agreements::{self as agreements_api, NewAgreement};
use crate::http::handlers::investor_payouts::{self as payouts_api, NewPayout};
use crate::http::handlers::investor_statements::{self as statements_api, StatementMonth};
use crate::http::handlers::investors as api;
use crate::http::handlers::investors::NewInvestor;
use crate::http::handlers::payroll_web::units;
use crate::models::{Investor, InvestorAgreement, InvestorPayout, User};

/// Investors with every agreement and payout; seeing the list already needs company-wide investor access.
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let Json(investors) = api::index(Authenticated(user)).await?;
    let agreements = InvestorAgreement::query()
        .order_by(InvestorAgreement::starts_on.desc())
        .get()
        .await?;
    let payouts = InvestorPayout::query()
        .order_by(InvestorPayout::paid_on.desc())
        .order_by(InvestorPayout::id.desc())
        .get()
        .await?;
    Ok(inertia::render(
        "Investors/Index",
        props! { investors, agreements, payouts, units => units().await? },
    ))
}

pub async fn store(user: Authenticated<User>, input: Valid<NewInvestor>) -> laravel::Result<Redirect> {
    let Created(investor) = api::store(user, input).await?;
    inertia::flash("toast", "Investor added.")?;
    Ok(Redirect::to(format!("/investors/{}", investor.id)))
}

pub async fn show(Authenticated(user): Authenticated<User>, investor: Investor) -> laravel::Result<Page> {
    let Json(agreements) = agreements_api::index(Authenticated(user.clone()), investor.clone()).await?;
    let Json(investor) = api::show(Authenticated(user), investor).await?;
    Ok(inertia::render(
        "Investors/Show",
        props! { investor, agreements, units => units().await? },
    ))
}

pub async fn store_agreement(
    user: Authenticated<User>,
    investor: Investor,
    input: Valid<NewAgreement>,
) -> laravel::Result<Redirect> {
    let Created(agreement) = agreements_api::store(user, investor, input).await?;
    inertia::flash("toast", "Agreement saved.")?;
    Ok(Redirect::to(format!("/investor-agreements/{}", agreement.id)))
}

pub async fn show_agreement(
    Authenticated(user): Authenticated<User>,
    investor_agreement: InvestorAgreement,
) -> laravel::Result<Page> {
    let investor = Investor::find_or_fail(investor_agreement.investor_id).await?;
    let Json(detail) = agreements_api::show(Authenticated(user), investor_agreement).await?;
    Ok(inertia::render(
        "Investors/Agreement",
        props! { investor, detail, units => units().await? },
    ))
}

pub async fn store_statement(
    user: Authenticated<User>,
    investor_agreement: InvestorAgreement,
    input: Valid<StatementMonth>,
) -> laravel::Result<Redirect> {
    let _ = statements_api::store(user, investor_agreement, input).await?;
    inertia::flash("toast", "Statement worked out.")?;
    Ok(Redirect::back())
}

pub async fn store_payout(
    user: Authenticated<User>,
    investor_agreement: InvestorAgreement,
    input: Valid<NewPayout>,
) -> laravel::Result<Redirect> {
    let _ = payouts_api::store(user, investor_agreement, input).await?;
    inertia::flash("toast", "Payout recorded.")?;
    Ok(Redirect::back())
}
