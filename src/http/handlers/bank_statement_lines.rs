use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::access;
use crate::models::{Action, BankStatementLine, Module, MoneyAccount, StatementLineStatus, User};

#[laravel::query]
#[derive(Default)]
pub struct LineFilters {
    status: Option<StatementLineStatus>,
    from: Option<Date>,
    to: Option<Date>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    money_account: MoneyAccount,
    Query(filters): Query<LineFilters>,
) -> laravel::Result<Json<Paginator<BankStatementLine>>> {
    access::authorize(
        &user,
        Module::Banking,
        Action::View,
        Some(money_account.business_unit_id),
    )
    .await?;

    let mut query = BankStatementLine::query().filter(BankStatementLine::money_account_id.eq(money_account.id));
    if let Some(status) = filters.status {
        query = query.filter(BankStatementLine::status.eq(status));
    }
    if let Some(from) = filters.from {
        query = query.filter(BankStatementLine::posted_on.ge(from));
    }
    if let Some(to) = filters.to {
        query = query.filter(BankStatementLine::posted_on.le(to));
    }

    Ok(Json(
        query
            .order_by(BankStatementLine::posted_on)
            .order_by(BankStatementLine::id)
            .paginate(100)
            .await?,
    ))
}
