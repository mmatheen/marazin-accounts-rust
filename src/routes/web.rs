use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::payroll::{
    apit_certificates, bank_files, payroll_journals, payroll_reports, payslip_pdfs, statutory_returns,
};
use crate::http::handlers::payroll_web::{
    approval_rules, attendance, employees, leave, loans, pay_rules, reports, runs, statutory,
};
use crate::http::handlers::{dashboard, selected_unit, sessions, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.post("/logout", sessions::destroy);
        route.put("/selected-unit", selected_unit::update);

        route.prefix("/payroll").group(payroll_routes);
        route.prefix("/academy").group(super::academy_web::routes);
        super::management::routes(route);
        super::accounting::routes(route);
        super::admin::routes(route);
    });

    route.fallback(async || laravel::abort(404));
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
    route.post("/attendance-confirmations", attendance::store_confirmation);
    route.post("/device-id-links", attendance::store_link);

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

    route.get("/settings", async || Redirect::to("/payroll/settings/pay-rules"));
    route.get("/settings/pay-rules", pay_rules::index);
    route.patch("/settings/pay-rules/employees/{employee}", pay_rules::update_shift);
    route.patch("/settings/pay-rules/employments/{employment}", pay_rules::update_rules);
    route.get("/settings/statutory", statutory::index);
    route.get("/settings/approval-rules", approval_rules::index);
    route.put("/settings/approval-rules/{transaction_type}", approval_rules::update);

    route.get("/returns/{kind}", statutory_returns::show);
    route.get("/reports/{name}", payroll_reports::show);
}
