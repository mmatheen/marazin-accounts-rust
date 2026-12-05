use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::ApiTokens;
use crate::http::handlers::payroll::*;
use crate::http::handlers::{api_tokens, approval_decisions, approvals};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.post("/tokens", api_tokens::store);

    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.get("/me", api_tokens::me);

        route.get("/approvals", approvals::index);
        route.post("/approvals/{id}/approve", approval_decisions::approve);
        route.post("/approvals/{id}/reject", approval_decisions::reject);
        route.post("/approvals/{id}/resubmit", approval_decisions::resubmit);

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

    route.get("/returns/{kind}", statutory_returns::show);
    route.get("/reports/{name}", payroll_reports::show);
}
