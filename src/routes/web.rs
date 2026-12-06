use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::accounting_web::{accounting, banking, purchases, sales};
use crate::http::handlers::payroll::{
    apit_certificates, bank_files, payroll_journals, payroll_reports, payslip_pdfs, statutory_returns,
};
use crate::http::handlers::payroll_web::{attendance, employees, leave, loans, reports, runs};
use crate::http::handlers::{dashboard, sessions, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.post("/logout", sessions::destroy);

        route.prefix("/payroll").group(payroll_routes);
        route.prefix("/sales").group(sales_routes);
        route.prefix("/purchases").group(purchases_routes);
        route.prefix("/banking").group(banking_routes);
        route.prefix("/accounting").group(accounting_routes);
        route.get("/settings/accounting", accounting::settings);
    });

    route.fallback(async || laravel::abort(404));
}

fn sales_routes(route: &mut Router) {
    route.get("/invoices", sales::invoices);
    route.post("/invoices", sales::store_invoice);
    route.get("/invoices/{invoice}", sales::invoice);
    route.patch("/invoices/{invoice}", sales::update_invoice);
    route.post("/invoices/{invoice}/issue", sales::issue_invoice);
    route.post("/invoices/{invoice}/void", sales::void_invoice);
    route.post("/invoices/{invoice}/credit-notes", sales::store_credit_note);
    route.post("/invoices/{invoice}/refunds", sales::store_refund);

    route.get("/payments", sales::payments);
    route.post("/payments", sales::store_payment);

    route.get("/clients", sales::clients_index);
    route.post("/clients", sales::store_client);
    route.get("/clients/{client}", sales::client);
    route.patch("/clients/{client}", sales::update_client);

    route.get("/quotes", sales::quotations);
    route.post("/quotes", sales::store_quotation);
    route.post("/quotes/{quotation}/submission", sales::submit_quotation);
    route.post("/quotes/{quotation}/conversion", sales::convert_quotation);

    route.get("/recurring-invoices", sales::recurring);
    route.post("/recurring-invoices", sales::store_recurring);
    route.patch("/recurring-invoices/{recurring_invoice}", sales::update_recurring);

    route.get("/projects", sales::projects);
    route.post("/projects", sales::store_project);
    route.patch("/projects/{project}", sales::update_project);
}

fn purchases_routes(route: &mut Router) {
    route.get("/bills", purchases::bills);
    route.post("/bills", purchases::store_bill);
    route.get("/bills/{bill}", purchases::bill);
    route.post("/bills/{bill}/attachment", purchases::attach_receipt);
    route.post("/bills/{bill}/submission", purchases::submit_bill);
    route.post("/bills/{bill}/vendor-credits", purchases::store_credit);

    route.get("/expenses", purchases::expenses);

    route.get("/payments", purchases::payments);
    route.post("/payments", purchases::store_payment);

    route.get("/vendors", purchases::vendors_index);
    route.post("/vendors", purchases::store_vendor);
    route.patch("/vendors/{vendor}", purchases::update_vendor);
}

fn banking_routes(route: &mut Router) {
    route.get("/", banking::accounts_index);
    route.post("/accounts", banking::store_account);
    route.get("/accounts/{money_account}", banking::account);
    route.patch("/accounts/{money_account}", banking::update_account);
    route.post("/accounts/{money_account}/statements", banking::import_statement);
    route.post("/statement-lines/{bank_statement_line}/match", banking::match_line);
    route.post("/accounts/{money_account}/reconciliations", banking::reconcile);
    route.post("/accounts/{money_account}/vouchers", banking::store_voucher);
    route.post("/accounts/{money_account}/counts", banking::store_count);
    route.post("/accounts/{money_account}/top-ups", banking::store_top_up);
    route.post("/transfers", banking::store_transfer);

    route.get("/rules", banking::rules);
    route.post("/rules", banking::store_rule);
    route.delete("/rules/{bank_rule}", banking::destroy_rule);
}

fn accounting_routes(route: &mut Router) {
    route.get("/journals", accounting::journals);
    route.post("/journals", accounting::store_journal);
    route.get("/journals/{journal_entry}", accounting::journal);
    route.post("/journals/{journal_entry}/reversal", accounting::reverse_journal);

    route.get("/recurring-journals", accounting::recurring);
    route.post("/recurring-journals", accounting::store_recurring);
    route.patch("/recurring-journals/{recurring_journal}", accounting::update_recurring);

    route.get("/accounts", accounting::accounts_index);
    route.post("/accounts", accounting::store_account);
    route.get("/accounts/{account}", accounting::account);
    route.patch("/accounts/{account}", accounting::update_account);

    route.post("/period-closes", accounting::close_period);
    route.delete("/period-closes/{ledger_period}", accounting::reopen_period);
    route.post("/year-end-closes", accounting::close_year);
    route.post("/opening-balances", accounting::store_opening_balances);
    route.patch("/tax-settings/{business_unit}", accounting::update_tax);
}

fn payroll_routes(route: &mut Router) {
    route.get("/employees", employees::index);
    route.post("/employees", employees::store);
    route.get("/employees/{employee}", employees::show);
    route.post("/employees/{employee}/employments", employees::store_employment);
    route.post(
        "/employments/{employment}/salary-revisions",
        employees::store_salary_revision,
    );
    route.get("/employees/{employee}/apit-certificate", apit_certificates::show);

    route.get("/attendance", attendance::index);
    route.post("/attendance-imports", attendance::store_import);
    route.post("/attendance-builds", attendance::store_build);
    route.post("/attendance-days", attendance::store_day);
    route.patch("/attendance-days/{attendance_day}", attendance::update_day);

    route.get("/leave", leave::index);
    route.post("/leave-requests", leave::store);

    route.get("/loans", loans::index);
    route.post("/staff-loans", loans::store);
    route.patch("/staff-loans/{staff_loan}", loans::update);

    route.get("/runs", runs::index);
    route.post("/runs", runs::store);
    route.get("/runs/{payroll_run}", runs::show);
    route.delete("/runs/{payroll_run}", runs::destroy);
    route.post("/runs/{payroll_run}/inputs", runs::store_input);
    route.delete("/runs/{payroll_run}/inputs/{input}", runs::destroy_input);
    route.post("/runs/{payroll_run}/calculation", runs::calculate);
    route.post("/runs/{payroll_run}/submission", runs::submit);
    route.post("/runs/{payroll_run}/lock", runs::lock);
    route.post("/runs/{payroll_run}/deliveries", runs::deliver);
    route.get("/runs/{payroll_run}/bank-file", bank_files::show);
    route.get("/runs/{payroll_run}/journal", payroll_journals::show);
    route.get("/payslips/{payslip}/pdf", payslip_pdfs::show);

    route.get("/reports", reports::index);
    route.get("/returns/{kind}", statutory_returns::show);
    route.get("/reports/{name}", payroll_reports::show);
}
