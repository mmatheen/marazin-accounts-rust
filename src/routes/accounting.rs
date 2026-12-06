//! Screens for sales, purchases and banking, and the general ledger (spec section 6, docs/UI-REFERENCE.md).

use laravel::prelude::*;

use crate::http::handlers::accounting_web::{accounting, banking, purchases, sales};

pub fn routes(route: &mut Router) {
    route.prefix("/sales").group(sales_routes);
    route.prefix("/purchases").group(purchases_routes);
    route.prefix("/banking").group(banking_routes);
    route.prefix("/accounting").group(accounting_routes);
    route.get("/settings/accounting", accounting::settings);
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
