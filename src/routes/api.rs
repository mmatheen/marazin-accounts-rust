use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::ApiTokens;
use crate::http::handlers::{
    account_ledgers, accounts, api_tokens, approval_decisions, approvals, budget_variance_exports, budgets,
    client_payments, client_refunds, client_statements, clients, credit_notes, devices, financial_reports,
    investor_agreements, investor_payouts, investor_statement_exports, investor_statements, investors, invoice_issues,
    invoice_voids, invoices, journal_entries, journal_entry_reversals, my_investments, owner_dashboard,
    payhere_notifications, period_actuals, period_closes, quotation_conversions, quotation_submissions, quotations,
    recurring_invoices, trial_balances, year_end_closes,
};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.post("/tokens", api_tokens::store);
    route.post("/payhere/notify", payhere_notifications::store);
    route.post(
        "/academy/payhere/notify",
        crate::http::handlers::academy::payhere_notifications::store,
    );

    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.get("/me", api_tokens::me);
        route.get("/dashboard", owner_dashboard::show);
        route.post("/devices", devices::store);
        route.delete("/devices", devices::destroy);

        route.get("/approvals", approvals::index);
        route.post("/approvals/{id}/approve", approval_decisions::approve);
        route.post("/approvals/{id}/reject", approval_decisions::reject);
        route.post("/approvals/{id}/resubmit", approval_decisions::resubmit);

        route.get("/investors", investors::index);
        route.post("/investors", investors::store);
        route.get("/investors/{investor}", investors::show);
        route.get("/investors/{investor}/agreements", investor_agreements::index);
        route.post("/investors/{investor}/agreements", investor_agreements::store);
        route.get("/investor-agreements/{investor_agreement}", investor_agreements::show);
        route.get(
            "/investor-agreements/{investor_agreement}/statements",
            investor_statements::index,
        );
        route.post(
            "/investor-agreements/{investor_agreement}/statements",
            investor_statements::store,
        );
        route.get(
            "/investor-agreements/{investor_agreement}/payouts",
            investor_payouts::index,
        );
        route.post(
            "/investor-agreements/{investor_agreement}/payouts",
            investor_payouts::store,
        );
        route.get("/investor-statements/{investor_statement}", investor_statements::show);
        route.get(
            "/investor-statements/{investor_statement}/export",
            investor_statement_exports::show,
        );
        route.get("/my/investments", my_investments::index);

        route.get("/period-actuals", period_actuals::index);
        route.put("/period-actuals", period_actuals::store);

        route.get("/budgets", budgets::index);
        route.post("/budgets", budgets::store);
        route.get("/budgets/{budget}", budgets::show);
        route.get("/budgets/{budget}/export", budget_variance_exports::show);

        route.get("/accounts", accounts::index);
        route.post("/accounts", accounts::store);
        route.patch("/accounts/{account}", accounts::update);
        route.get("/accounts/{account}/ledger", account_ledgers::show);
        route.get("/journal-entries", journal_entries::index);
        route.post("/journal-entries", journal_entries::store);
        route.get("/journal-entries/{journal_entry}", journal_entries::show);
        route.post(
            "/journal-entries/{journal_entry}/reversal",
            journal_entry_reversals::store,
        );
        route.get("/trial-balance", trial_balances::show);
        route.get("/financial-reports/{statement}", financial_reports::show);
        route.post("/period-closes", period_closes::store);
        route.delete("/period-closes/{ledger_period}", period_closes::destroy);
        route.post("/year-end-closes", year_end_closes::store);

        route.get("/clients", clients::index);
        route.post("/clients", clients::store);
        route.get("/clients/{client}", clients::show);
        route.patch("/clients/{client}", clients::update);
        route.get("/clients/{client}/statement", client_statements::show);
        route.get("/quotations", quotations::index);
        route.post("/quotations", quotations::store);
        route.get("/quotations/{quotation}", quotations::show);
        route.post("/quotations/{quotation}/submission", quotation_submissions::store);
        route.post("/quotations/{quotation}/conversion", quotation_conversions::store);
        route.get("/invoices", invoices::index);
        route.post("/invoices", invoices::store);
        route.get("/invoices/{invoice}", invoices::show);
        route.patch("/invoices/{invoice}", invoices::update);
        route.post("/invoices/{invoice}/issue", invoice_issues::store);
        route.post("/invoices/{invoice}/void", invoice_voids::store);
        route.post("/invoices/{invoice}/credit-notes", credit_notes::store);
        route.post("/invoices/{invoice}/refunds", client_refunds::store);
        route.get("/client-payments", client_payments::index);
        route.post("/client-payments", client_payments::store);
        route.get("/recurring-invoices", recurring_invoices::index);
        route.post("/recurring-invoices", recurring_invoices::store);
        route.patch("/recurring-invoices/{recurring_invoice}", recurring_invoices::update);
        route.prefix("/academy").group(super::academy::routes);
    });
}
