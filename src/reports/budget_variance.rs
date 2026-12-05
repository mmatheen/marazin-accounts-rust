use std::collections::BTreeMap;

use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::actions::investor_statements::month_label;
use crate::models::{Budget, BudgetLine, Metric, PeriodActual};
use crate::support::reports::{Cell, Report};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Variance {
    pub period: Date,
    pub metric: Metric,
    pub budget: Decimal,
    pub actual: Option<Decimal>,
    pub variance: Option<Decimal>,
    pub variance_percent: Option<Decimal>,
    pub favourable: Option<bool>,
}

/// Budget against actuals for every budgeted month and metric (spec 7.2). Months with
/// no actual yet show the budget alone.
pub async fn lines(budget: &Budget) -> laravel::Result<Vec<Variance>> {
    let budgeted = budget.lines().order_by(BudgetLine::period).get().await?;
    let actuals: BTreeMap<(Date, Metric), Decimal> = PeriodActual::query()
        .filter(PeriodActual::for_scope(budget.scope_type, budget.scope_id))
        .filter(PeriodActual::period.is_in(budgeted.iter().map(|line| line.period).collect::<Vec<_>>()))
        .get()
        .await?
        .into_iter()
        .map(|actual| ((actual.period, actual.metric), actual.amount))
        .collect();

    let mut lines: Vec<Variance> = budgeted
        .into_iter()
        .map(|line| {
            let actual = actuals.get(&(line.period, line.metric)).cloned();
            compare(line.period, line.metric, line.amount, actual)
        })
        .collect();
    lines.sort_by_key(|line| (line.period, line.metric));

    Ok(lines)
}

pub fn compare(period: Date, metric: Metric, budget: Decimal, actual: Option<Decimal>) -> Variance {
    let variance = actual.as_ref().map(|actual| actual - &budget);
    let variance_percent = variance
        .as_ref()
        .filter(|_| !budget.is_zero())
        .map(|variance| (variance * Decimal::from(100) / budget.abs()).round(1));
    let favourable = variance.as_ref().map(|variance| {
        let zero = Decimal::default();
        if metric.is_cost() {
            *variance <= zero
        } else {
            *variance >= zero
        }
    });

    Variance {
        period,
        metric,
        budget,
        actual,
        variance,
        variance_percent,
        favourable,
    }
}

pub async fn build(budget: &Budget) -> laravel::Result<Report> {
    let mut report = Report::new("Budget vs actual")
        .detail(format!("{} — {}", budget.name, budget.scope_name))
        .text_column("Month")
        .text_column("Measure")
        .number_column("Budget")
        .number_column("Actual")
        .number_column("Variance")
        .number_column("Variance %");

    for line in lines(budget).await? {
        let value = |amount: Option<Decimal>| match amount {
            Some(amount) if line.metric.is_money() => Cell::Money(amount),
            Some(amount) => Cell::Count(amount),
            None => Cell::Empty,
        };
        report.row([
            Cell::text(month_label(line.period)),
            Cell::text(line.metric.label()),
            value(Some(line.budget.clone())),
            value(line.actual.clone()),
            value(line.variance.clone()),
            line.variance_percent.clone().map_or(Cell::Empty, Cell::Percent),
        ]);
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use laravel::time::civil::date;

    use super::*;

    fn d(value: &str) -> Decimal {
        value.parse().unwrap()
    }

    #[test]
    fn beating_a_revenue_budget_is_favourable() {
        let line = compare(date(2026, 11, 1), Metric::Revenue, d("1000"), Some(d("1100")));

        assert_eq!(line.variance, Some(d("100")));
        assert_eq!(line.variance_percent, Some(d("10.0")));
        assert_eq!(line.favourable, Some(true));
    }

    #[test]
    fn overspending_is_unfavourable() {
        let line = compare(date(2026, 11, 1), Metric::Expenses, d("1000"), Some(d("1200")));

        assert_eq!(line.favourable, Some(false));
    }

    #[test]
    fn a_month_without_actuals_has_no_variance() {
        let line = compare(date(2026, 12, 1), Metric::Leads, d("40"), None);

        assert_eq!(line.variance, None);
        assert_eq!(line.favourable, None);
    }
}
