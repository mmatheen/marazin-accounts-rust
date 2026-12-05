use laravel::numeric::Decimal;

use crate::actions::investor_statements::month_label;
use crate::models::{Investor, InvestorAgreement, InvestorPayout, InvestorStatement};
use crate::support::reports::{Cell, Report};

/// The monthly investor statement (spec 7.1): scope P&L, profit share, payouts and
/// advances outstanding.
pub async fn build(statement: &InvestorStatement) -> laravel::Result<Report> {
    let agreement = InvestorAgreement::find_or_fail(statement.investor_agreement_id).await?;
    let investor = Investor::find_or_fail(agreement.investor_id).await?;
    let month_end = statement.period.last_of_month();
    let paid_this_month: Option<Decimal> = agreement
        .payouts()
        .filter(InvestorPayout::paid_on.between(statement.period, month_end))
        .sum(InvestorPayout::amount)
        .await?;

    let mut report = Report::new("Investor statement")
        .detail(format!("{} — agreement {}", investor.name, agreement.reference))
        .detail(format!("{} · {}", agreement.scope_name, month_label(statement.period)))
        .detail(format!(
            "Profit share {}% on {} net profit",
            agreement.profit_share_percent.normalized(),
            match agreement.profit_basis {
                crate::models::ProfitBasis::Cash => "cash",
                crate::models::ProfitBasis::Accrual => "accrual",
            }
        ))
        .text_column("")
        .number_column("Amount (LKR)");

    report.section("Scope profit and loss");
    if let Some(revenue) = &statement.revenue {
        report.row([Cell::text("Revenue"), Cell::Money(revenue.clone())]);
    }
    if let Some(expenses) = &statement.expenses {
        report.row([Cell::text("Expenses"), Cell::Money(-expenses.clone())]);
    }
    report.total([
        Cell::text("Net profit for the month"),
        Cell::Money(statement.scope_profit.clone()),
    ]);

    report.section("Profit share");
    report.row([
        Cell::text("Loss brought forward"),
        Cell::Money(-statement.loss_brought_forward.clone()),
    ]);
    report.row([
        Cell::text("Profit subject to share"),
        Cell::Money(statement.profit_base.clone()),
    ]);
    report.row([
        Cell::text("Investor's share"),
        Cell::Money(statement.share_amount.clone()),
    ]);
    report.row([
        Cell::text("Advance recovered"),
        Cell::Money(-statement.advance_recovered.clone()),
    ]);
    report.row([
        Cell::text("Minimum payout top-up"),
        Cell::Money(statement.minimum_top_up.clone()),
    ]);
    report.total([
        Cell::text("Payout due for the month"),
        Cell::Money(statement.payout_due.clone()),
    ]);

    report.section("Balances");
    report.row([
        Cell::text("Paid during the month"),
        Cell::Money(paid_this_month.unwrap_or_default()),
    ]);
    report.row([
        Cell::text("Loss carried forward"),
        Cell::Money(statement.loss_carried_forward.clone()),
    ]);
    report.row([
        Cell::text("Advances outstanding"),
        Cell::Money(statement.advance_outstanding.clone()),
    ]);

    Ok(report)
}
