use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::ApiTokens;
use crate::http::handlers::{
    account_ledgers, accounts, api_tokens, approval_decisions, approvals, bank_reconciliations, bank_rules,
    bank_statement_imports, bank_statement_line_matches, bank_statement_lines, bill_attachments, bill_submissions,
    bills, client_payments, client_refunds, client_statements, clients, credit_notes, fund_transfers, invoice_issues,
    invoice_voids, invoices, journal_entries, journal_entry_reversals, money_account_balances, money_accounts,
    period_closes, petty_cash_counts, petty_cash_top_ups, petty_cash_vouchers, quotation_conversions,
    quotation_submissions, quotations, recurring_invoices, trial_balances, vendor_credits, vendor_payments, vendors,
    year_end_closes,
};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.post("/tokens", api_tokens::store);

    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.get("/me", api_tokens::me);

        route.get("/approvals", approvals::index);
        route.post("/approvals/{id}/approve", approval_decisions::approve);
        route.post("/approvals/{id}/reject", approval_decisions::reject);
        route.post("/approvals/{id}/resubmit", approval_decisions::resubmit);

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

        route.get("/vendors", vendors::index);
        route.post("/vendors", vendors::store);
        route.get("/vendors/{vendor}", vendors::show);
        route.patch("/vendors/{vendor}", vendors::update);
        route.get("/bills", bills::index);
        route.post("/bills", bills::store);
        route.get("/bills/{bill}", bills::show);
        route.post("/bills/{bill}/attachment", bill_attachments::store);
        route.post("/bills/{bill}/submission", bill_submissions::store);
        route.post("/bills/{bill}/vendor-credits", vendor_credits::store);
        route.get("/vendor-payments", vendor_payments::index);
        route.post("/vendor-payments", vendor_payments::store);

        route.get("/money-accounts", money_accounts::index);
        route.post("/money-accounts", money_accounts::store);
        route.get("/money-accounts/{money_account}", money_accounts::show);
        route.patch("/money-accounts/{money_account}", money_accounts::update);
        route.get("/money-accounts/{money_account}/balance", money_account_balances::show);
        route.post("/money-accounts/{money_account}/top-ups", petty_cash_top_ups::store);
        route.post("/money-accounts/{money_account}/vouchers", petty_cash_vouchers::store);
        route.post("/money-accounts/{money_account}/counts", petty_cash_counts::store);
        route.post(
            "/money-accounts/{money_account}/statements",
            bank_statement_imports::store,
        );
        route.get(
            "/money-accounts/{money_account}/statement-lines",
            bank_statement_lines::index,
        );
        route.post(
            "/money-accounts/{money_account}/reconciliations",
            bank_reconciliations::store,
        );
        route.post(
            "/bank-statement-lines/{bank_statement_line}/match",
            bank_statement_line_matches::store,
        );
        route.get("/bank-rules", bank_rules::index);
        route.post("/bank-rules", bank_rules::store);
        route.delete("/bank-rules/{bank_rule}", bank_rules::destroy);
        route.get("/fund-transfers", fund_transfers::index);
        route.post("/fund-transfers", fund_transfers::store);
    });
}
