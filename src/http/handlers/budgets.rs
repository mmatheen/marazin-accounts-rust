use laravel::db;
use laravel::http::Created;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::access::{self, UnitAccess};
use crate::audit::{self, Entry};
use crate::models::{
    Action, Budget, BudgetLine, BudgetPolicy, BusinessUnit, Metric, Module, ScopeType, User, month_of,
};
use crate::reports::budget_variance::{self, Variance};

#[laravel::input]
#[validate(authenticated)]
pub struct NewBudget {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, exists(BusinessUnit::id))]
    business_unit_id: u64,
    #[validate(required)]
    scope_type: ScopeType,
    #[validate(required)]
    scope_id: u64,
    #[validate(required, max_length(255))]
    scope_name: String,
    #[validate(required)]
    starts_on: Date,
    #[validate(max_items(500))]
    #[serde(default)]
    lines: Vec<NewLine>,
}

#[laravel::input]
pub struct NewLine {
    #[validate(required)]
    period: Date,
    #[validate(required)]
    metric: Metric,
    #[validate(required)]
    amount: Decimal,
}

#[derive(Serialize)]
pub struct BudgetDetail {
    #[serde(flatten)]
    budget: Budget,
    lines: Vec<Variance>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<Budget>>> {
    let query = Budget::query().order_by(Budget::starts_on.desc()).order_by(Budget::id);

    let budgets = match access::units_for(&user, Module::Reports, Action::View).await? {
        UnitAccess::All => query.get().await?,
        UnitAccess::Only(units) => query.filter(Budget::business_unit_id.is_in(units)).get().await?,
    };

    Ok(Json(budgets))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewBudget>,
) -> laravel::Result<Created<Budget>> {
    access::authorize(&user, Module::Ledger, Action::Create, Some(input.business_unit_id)).await?;

    let budget = db::transaction(async |_| {
        let budget = create!(Budget {
            name: &input.name,
            business_unit_id: input.business_unit_id,
            scope_type: input.scope_type,
            scope_id: input.scope_id,
            scope_name: &input.scope_name,
            starts_on: input.starts_on,
        })
        .await?;

        for line in &input.lines {
            BudgetLine::update_or_create(
                BudgetLine::budget_id.eq(budget.id)
                    & BudgetLine::period.eq(month_of(line.period))
                    & BudgetLine::metric.eq(line.metric),
                create!(BudgetLine {
                    amount: &line.amount,
                    ..
                }),
            )
            .await?;
        }

        audit::record(
            Some(&user),
            Entry::new("budget.created", "budget", budget.id)
                .unit(budget.business_unit_id)
                .after(&budget),
        )
        .await?;

        Ok(budget)
    })
    .await?;

    Ok(Created(budget))
}

pub async fn show(Authenticated(user): Authenticated<User>, budget: Budget) -> laravel::Result<Json<BudgetDetail>> {
    user.authorize(BudgetPolicy::view, &budget).await?;

    let lines = budget_variance::lines(&budget).await?;

    Ok(Json(BudgetDetail { budget, lines }))
}
