use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::ApiTokens;
use crate::http::handlers::payroll::*;
use crate::http::handlers::{
    account_ledgers, accounts, api_tokens, approval_decisions, approvals, bank_reconciliations, bank_rules,
    bank_statement_imports, bank_statement_line_matches, bank_statement_lines, bill_attachments, bill_submissions,
    bills, budget_variance_exports, budgets, client_payments, client_refunds, client_statements, clients, credit_notes,
    devices, financial_reports, fund_transfers, investor_agreements, investor_payouts, investor_statement_exports,
    investor_statements, investors, invoice_issues, invoice_voids, invoices, journal_entries, journal_entry_reversals,
    money_account_balances, money_accounts, my_investments, opening_balances, owner_dashboard, payables_aging,
    payhere_notifications, period_actuals, period_closes, petty_cash_counts, petty_cash_top_ups, petty_cash_vouchers,
    projects, quotation_conversions, quotation_submissions, quotations, receivables_aging, recurring_invoices,
    recurring_journals, tax_settings, trial_balances, vendor_credits, vendor_payments, vendors, year_end_closes,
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
        route.post("/opening-balances", opening_balances::store);
        route.get("/recurring-journals", recurring_journals::index);
        route.post("/recurring-journals", recurring_journals::store);
        route.patch("/recurring-journals/{recurring_journal}", recurring_journals::update);
        route.get("/business-units/{business_unit}/tax-settings", tax_settings::show);
        route.patch("/business-units/{business_unit}/tax-settings", tax_settings::update);

        route.get("/receivables-aging", receivables_aging::show);
        route.get("/payables-aging", payables_aging::show);
        route.get("/projects", projects::index);
        route.post("/projects", projects::store);
        route.patch("/projects/{project}", projects::update);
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

        route.prefix("/academy").group(super::academy::routes);
        route.prefix("/payroll").group(payroll_routes);
    });
}

fn payroll_routes(route: &mut Router) {
    route.get("/employees", employees::index);
    route.post("/employees", employees::store);
    route.get("/employees/{employee}", employees::show);
    route.patch("/employees/{employee}", employees::update);
    route.post("/employees/{employee}/employments", employments::store);
    route.patch("/employments/{employment}", employments::update);
    route.get("/employments/{employment}/salary-revisions", salary_revisions::index);
    route.post("/employments/{employment}/salary-revisions", salary_revisions::store);
    route.get("/salary-revisions/{salary_revision}", salary_revisions::show);
    route.get("/employees/{employee}/leave-entitlements", leave_entitlements::index);
    route.post("/employees/{employee}/leave-entitlements", leave_entitlements::store);
    route.get("/employees/{employee}/leave-balance", leave_balances::show);
    route.get("/employees/{employee}/apit-certificate", apit_certificates::show);

    route.get("/salary-components", salary_components::index);
    route.post("/salary-components", salary_components::store);
    route.patch("/salary-components/{salary_component}", salary_components::update);
    route.get("/statutory-rate-sets", statutory_rate_sets::index);
    route.post("/statutory-rate-sets", statutory_rate_sets::store);
    route.get("/holidays", holidays::index);
    route.post("/holidays", holidays::store);
    route.delete("/holidays/{holiday}", holidays::destroy);
    route.get("/leave-types", leave_types::index);
    route.post("/leave-types", leave_types::store);
    route.get("/leave-requests", leave_requests::index);
    route.post("/leave-requests", leave_requests::store);
    route.get("/leave-requests/{leave_request}", leave_requests::show);

    route.get("/attendance-imports", attendance_imports::index);
    route.post("/attendance-imports", attendance_imports::store);
    route.post("/attendance-builds", attendance_builds::store);
    route.get("/attendance-days", attendance_days::index);
    route.post("/attendance-days", attendance_days::store);
    route.patch("/attendance-days/{attendance_day}", attendance_days::update);
    route.post("/attendance-confirmations", attendance_confirmations::store);
    route.get("/unmatched-device-ids", unmatched_device_ids::index);
    route.post("/device-id-links", device_id_links::store);

    route.get("/staff-loans", staff_loans::index);
    route.post("/staff-loans", staff_loans::store);
    route.get("/staff-loans/{staff_loan}", staff_loans::show);
    route.patch("/staff-loans/{staff_loan}", staff_loans::update);

    route.get("/payroll-runs", payroll_runs::index);
    route.post("/payroll-runs", payroll_runs::store);
    route.get("/payroll-runs/{payroll_run}", payroll_runs::show);
    route.delete("/payroll-runs/{payroll_run}", payroll_runs::destroy);
    route.get("/payroll-runs/{payroll_run}/inputs", payroll_run_inputs::index);
    route.post("/payroll-runs/{payroll_run}/inputs", payroll_run_inputs::store);
    route.delete(
        "/payroll-runs/{payroll_run}/inputs/{input}",
        payroll_run_inputs::destroy,
    );
    route.post(
        "/payroll-runs/{payroll_run}/calculation",
        payroll_run_calculations::store,
    );
    route.post("/payroll-runs/{payroll_run}/submission", payroll_run_submissions::store);
    route.post("/payroll-runs/{payroll_run}/lock", payroll_run_locks::store);
    route.post("/payroll-runs/{payroll_run}/deliveries", payslip_deliveries::store);
    route.get("/payroll-runs/{payroll_run}/bank-file", bank_files::show);
    route.get("/payroll-runs/{payroll_run}/journal", payroll_journals::show);
    route.get("/payslips/{payslip}", payslips::show);
    route.get("/payslips/{payslip}/pdf", payslip_pdfs::show);

    route.get("/bank-file-templates", bank_file_templates::index);
    route.post("/bank-file-templates", bank_file_templates::store);
    route.patch("/bank-file-templates/{bank_file_template}", bank_file_templates::update);

    route.get("/apit-check", apit_checks::show);
    route.get("/approval-chains", approval_chains::index);
    route.put("/approval-chains/{transaction_type}", approval_chains::update);

    route.get("/returns/{kind}", statutory_returns::show);
    route.get("/reports/{name}", payroll_reports::show);
}
