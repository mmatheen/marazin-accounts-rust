//! Screens for investors, budgets, reports and monthly figures (spec section 7).

use laravel::prelude::*;

use crate::http::handlers::management_web::{approvals, budgets, investors, monthly_figures, reports};
use crate::http::handlers::{budget_variance_exports, financial_reports, investor_statement_exports};

pub fn routes(route: &mut Router) {
    route.post("/approvals/{id}/approve", approvals::approve);
    route.post("/approvals/{id}/reject", approvals::reject);

    route.get("/investors", investors::index);
    route.post("/investors", investors::store);
    route.get("/investors/{investor}", investors::show);
    route.post("/investors/{investor}/agreements", investors::store_agreement);
    route.get("/investor-agreements/{investor_agreement}", investors::show_agreement);
    route.post(
        "/investor-agreements/{investor_agreement}/statements",
        investors::store_statement,
    );
    route.post(
        "/investor-agreements/{investor_agreement}/payouts",
        investors::store_payout,
    );
    route.get(
        "/investor-statements/{investor_statement}/export",
        investor_statement_exports::show,
    );

    route.get("/budgets", budgets::index);
    route.post("/budgets", budgets::store);
    route.get("/budgets/{budget}", budgets::show);
    route.get("/budgets/{budget}/export", budget_variance_exports::show);

    route.get("/reports", reports::index);
    route.get("/reports/{statement}", reports::show);
    route.get("/reports/{statement}/export", financial_reports::show);

    route.get("/monthly-figures", monthly_figures::index);
    route.put("/monthly-figures", monthly_figures::store);
}
