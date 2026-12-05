use laravel::mail;
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::access;
use crate::actions::payroll::outputs;
use crate::mail::PayslipMail;
use crate::models::payroll::{Employee, PayrollRun, Payslip, PayslipChannel};
use crate::models::{Action, Module, User};

/// Sends every payslip in a locked run by each employee's channel (spec 4.6).
///
/// GUESS(input 15): no WhatsApp Business provider is set up yet, so WhatsApp payslips are marked `whatsapp_pending`
/// for sending by hand until the provider and its approved template are configured.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    payroll_run: PayrollRun,
) -> laravel::Result<Json<serde_json::Value>> {
    access::authorize(
        &user,
        Module::Payroll,
        Action::Export,
        Some(payroll_run.business_unit_id),
    )
    .await?;
    outputs::ensure_locked(&payroll_run)?;

    let payslips = Payslip::query()
        .filter(Payslip::payroll_run_id.eq(payroll_run.id))
        .get()
        .await?;
    let (mut emailed, mut whatsapp, mut no_contact) = (0, 0, 0);

    for mut payslip in payslips {
        let employee = Employee::find_or_fail(payslip.employee_id).await?;
        let wants_email = matches!(employee.payslip_channel, PayslipChannel::Email | PayslipChannel::Both);
        let wants_whatsapp = matches!(
            employee.payslip_channel,
            PayslipChannel::Whatsapp | PayslipChannel::Both
        );

        let mut status = Vec::new();
        if let (true, Some(email)) = (wants_email, employee.email.clone()) {
            let pdf = outputs::payslip_pdf(&payslip).await?;
            mail::to(email.as_str())
                .queue(PayslipMail::new(
                    &employee,
                    &payroll_run,
                    outputs::payslip_file_name(&payslip, &employee, &payroll_run),
                    pdf,
                ))
                .await?;
            emailed += 1;
            status.push("emailed");
        }
        if wants_whatsapp && employee.whatsapp_number.is_some() {
            whatsapp += 1;
            status.push("whatsapp_pending");
        }
        if status.is_empty() {
            no_contact += 1;
            status.push("no_contact");
        }

        update!(payslip {
            delivery_status: status.join(","),
            delivered_at: laravel::now()
        })
        .await?;
    }

    Ok(Json(
        json!({ "emailed": emailed, "whatsapp_pending": whatsapp, "no_contact": no_contact }),
    ))
}
