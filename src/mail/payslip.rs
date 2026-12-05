use laravel::mail::{Attachment, Mailable, Message};

use crate::config::payroll::Payroll;
use crate::models::payroll::{Employee, PayrollRun};

/// A payslip PDF sent to the employee (spec 4.6).
pub struct PayslipMail {
    pub employee_name: String,
    pub period: String,
    pub pdf: Attachment,
}

impl PayslipMail {
    pub fn new(employee: &Employee, run: &PayrollRun, file_name: String, pdf: Vec<u8>) -> Self {
        Self {
            employee_name: employee.full_name.clone(),
            period: run.period.strftime("%B %Y").to_string(),
            pdf: Attachment::from_bytes(pdf, file_name).content_type("application/pdf"),
        }
    }
}

impl Mailable for PayslipMail {
    fn build(&self) -> laravel::Result<Message> {
        let company = Payroll::current().company_name;
        Ok(Message::new()
            .subject(format!("Your payslip for {}", self.period))
            .text(format!(
                "Dear {},\n\nYour payslip for {} is attached.\n\n{company}",
                self.employee_name, self.period
            ))
            .attach(self.pdf.clone()))
    }
}
