//! Receivables and payables aging as a `Report`, so the Financial reports screen shows it and exports it like the
//! statements.

use laravel::numeric::Decimal;

use crate::actions::aging::{Aging, Buckets};
use crate::models::BusinessUnit;
use crate::support::reports::{Cell, Report};

pub async fn build(title: &str, party: &str, aging: &Aging, business_unit_id: Option<u64>) -> laravel::Result<Report> {
    let scope = match business_unit_id {
        Some(unit) => BusinessUnit::find_or_fail(unit).await?.name,
        None => "All units".to_string(),
    };

    let mut report = Report::new(title)
        .detail(format!("{scope} · as at {}", aging.as_of.strftime("%d %B %Y")))
        .text_column(party)
        .number_column("Documents")
        .number_column("Current")
        .number_column("1-30 days")
        .number_column("31-60 days")
        .number_column("61-90 days")
        .number_column("Over 90 days")
        .number_column("Total");

    for row in &aging.rows {
        report.row(cells(
            Cell::text(&row.name),
            Cell::Count(Decimal::from(row.documents as i64)),
            &row.buckets,
        ));
    }
    report.total(cells(Cell::text("Total"), Cell::Empty, &aging.totals));

    Ok(report)
}

fn cells(first: Cell, documents: Cell, buckets: &Buckets) -> Vec<Cell> {
    let money = |cents: i64| Cell::Money((Decimal::from(cents) / Decimal::from(100)).with_scale(2));
    vec![
        first,
        documents,
        money(buckets.current_cents),
        money(buckets.days_1_30_cents),
        money(buckets.days_31_60_cents),
        money(buckets.days_61_90_cents),
        money(buckets.over_90_cents),
        money(buckets.total_cents),
    ]
}
