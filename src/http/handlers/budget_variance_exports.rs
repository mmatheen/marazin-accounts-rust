use laravel::prelude::*;

use crate::http::handlers::investor_statement_exports::ExportOptions;
use crate::models::{Budget, BudgetPolicy, User};
use crate::reports::budget_variance;

pub async fn show(
    Authenticated(user): Authenticated<User>,
    budget: Budget,
    Query(options): Query<ExportOptions>,
) -> laravel::Result<Response> {
    user.authorize(BudgetPolicy::view, &budget).await?;

    let report = budget_variance::build(&budget).await?;

    report.respond(&format!("budget-vs-actual-{}", budget.id), options.format)
}
