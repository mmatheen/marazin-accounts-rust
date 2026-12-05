use laravel::errors::Status;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::time::civil::Date;

use crate::models::{InvestorAgreement, InvestorStatement, Metric, PeriodActual, month_of};
use crate::support::profit_share::{self, Balances};

#[derive(Debug, thiserror::Error, Status)]
pub enum StatementError {
    #[error("The agreement is not active in {0}.")]
    #[status(422)]
    Inactive(String),

    #[error("No {metric} has been recorded for {scope} in {month}.")]
    #[status(422)]
    MissingProfit {
        metric: &'static str,
        scope: String,
        month: String,
    },

    #[error("A statement for a later month already exists; regenerate from the latest month only.")]
    #[status(422)]
    LaterStatementExists,
}

/// Builds (or rebuilds) one month's statement, carrying losses and advances
/// forward from the month before.
pub async fn generate(agreement: &InvestorAgreement, month: Date) -> laravel::Result<InvestorStatement> {
    let period = month_of(month);

    if !agreement.is_active_in(period) {
        return Err(StatementError::Inactive(month_label(period)).into());
    }

    let later = agreement
        .statements()
        .filter(InvestorStatement::period.gt(period))
        .exists()
        .await?;
    if later {
        return Err(StatementError::LaterStatementExists.into());
    }

    let actuals = PeriodActual::query()
        .filter(PeriodActual::for_scope(agreement.scope_type, agreement.scope_id))
        .filter(PeriodActual::period.eq(period))
        .get()
        .await?;
    let figure = |metric: Metric| {
        actuals
            .iter()
            .find(|actual| actual.metric == metric)
            .map(|actual| actual.amount.clone())
    };

    let basis = agreement.profit_basis.metric();
    let Some(scope_profit) = figure(basis) else {
        return Err(StatementError::MissingProfit {
            metric: basis.label(),
            scope: agreement.scope_name.clone(),
            month: month_label(period),
        }
        .into());
    };

    let opening = agreement
        .statements()
        .filter(InvestorStatement::period.lt(period))
        .order_by(InvestorStatement::period.desc())
        .first()
        .await?
        .map(|previous| previous.closing())
        .unwrap_or_default();

    let month = profit_share::calculate(&agreement.terms(), &scope_profit, &opening);
    let Balances {
        loss_carried_forward,
        advance_outstanding,
    } = month.closing;

    InvestorStatement::update_or_create(
        InvestorStatement::investor_agreement_id.eq(agreement.id) & InvestorStatement::period.eq(period),
        create!(InvestorStatement {
            revenue: figure(Metric::Revenue),
            expenses: figure(Metric::Expenses),
            scope_profit,
            loss_brought_forward: opening.loss_carried_forward,
            profit_base: month.profit_base,
            share_amount: month.share_amount,
            advance_recovered: month.advance_recovered,
            minimum_top_up: month.minimum_top_up,
            payout_due: month.payout_due,
            loss_carried_forward,
            advance_outstanding,
            ..
        }),
    )
    .await
}

/// Payouts owed but not yet paid, across every statement and payout so far.
pub async fn payable_balance(agreement: &InvestorAgreement) -> laravel::Result<Decimal> {
    let due: Option<Decimal> = agreement.statements().sum(InvestorStatement::payout_due).await?;
    let paid: Option<Decimal> = agreement.payouts().sum(crate::models::InvestorPayout::amount).await?;

    Ok(due.unwrap_or_default() - paid.unwrap_or_default())
}

pub fn month_label(period: Date) -> String {
    period.strftime("%B %Y").to_string()
}
