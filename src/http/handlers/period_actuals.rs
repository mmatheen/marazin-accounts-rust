use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::access::{self, UnitAccess};
use crate::audit::{self, Entry};
use crate::models::{Action, BusinessUnit, Metric, Module, PeriodActual, ScopeType, User, month_of};

#[laravel::query]
pub struct ActualsFilter {
    pub business_unit_id: Option<u64>,
    pub scope_type: Option<ScopeType>,
    pub scope_id: Option<u64>,
    pub from: Option<Date>,
    pub to: Option<Date>,
}

/// One scope's figures for one month. Entered by hand while Zoho is the book of
/// record; the ledger and Academy modules will write the same rows later.
#[laravel::input]
#[validate(authenticated)]
pub struct MonthFigures {
    #[validate(required, exists(BusinessUnit::id))]
    business_unit_id: u64,
    #[validate(required)]
    scope_type: ScopeType,
    #[validate(required)]
    scope_id: u64,
    #[validate(required)]
    period: Date,
    #[validate(required, min_items(1), max_items(20))]
    figures: Vec<Figure>,
}

#[laravel::input]
pub struct Figure {
    #[validate(required)]
    metric: Metric,
    #[validate(required)]
    amount: Decimal,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filter): Query<ActualsFilter>,
) -> laravel::Result<Json<Vec<PeriodActual>>> {
    let mut query = PeriodActual::query()
        .order_by(PeriodActual::period)
        .order_by(PeriodActual::id);

    if let UnitAccess::Only(units) = access::units_for(&user, Module::Reports, Action::View).await? {
        query = query.filter(PeriodActual::business_unit_id.is_in(units));
    }
    if let Some(unit) = filter.business_unit_id {
        query = query.filter(PeriodActual::business_unit_id.eq(unit));
    }
    if let Some(scope_type) = filter.scope_type {
        query = query.filter(PeriodActual::scope_type.eq(scope_type));
    }
    if let Some(scope_id) = filter.scope_id {
        query = query.filter(PeriodActual::scope_id.eq(scope_id));
    }
    if let Some(from) = filter.from {
        query = query.filter(PeriodActual::period.ge(month_of(from)));
    }
    if let Some(to) = filter.to {
        query = query.filter(PeriodActual::period.le(month_of(to)));
    }

    Ok(Json(query.get().await?))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<MonthFigures>,
) -> laravel::Result<Json<Vec<PeriodActual>>> {
    access::authorize(&user, Module::Ledger, Action::Edit, Some(input.business_unit_id)).await?;
    if input.scope_type == ScopeType::Unit && input.scope_id != input.business_unit_id {
        laravel::validation::invalid!(scope_id => "A unit's figures must use the unit as the scope.");
    }

    let period = month_of(input.period);
    let saved = db::transaction(async |_| {
        let mut saved = Vec::new();

        for figure in &input.figures {
            let actual = PeriodActual::update_or_create(
                PeriodActual::scope_type.eq(input.scope_type)
                    & PeriodActual::scope_id.eq(input.scope_id)
                    & PeriodActual::period.eq(period)
                    & PeriodActual::metric.eq(figure.metric),
                create!(PeriodActual {
                    business_unit_id: input.business_unit_id,
                    amount: &figure.amount,
                    source: "manual",
                    ..
                }),
            )
            .await?;
            saved.push(actual);
        }

        audit::record(
            Some(&user),
            Entry::new("period_actuals.saved", "period_actual", saved[0].id)
                .unit(input.business_unit_id)
                .after(&saved),
        )
        .await?;

        Ok(saved)
    })
    .await?;

    Ok(Json(saved))
}
