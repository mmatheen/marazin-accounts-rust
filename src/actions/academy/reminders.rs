use laravel::model::update;
use laravel::prelude::*;
use laravel::sms;
use laravel::time::civil::Date;

use crate::config::academy::Academy;
use crate::models::academy::{Enrolment, Installment, Invoice, Student};

/// Texts students whose next instalment falls due within the reminder window (spec 5.3). Each
/// instalment is reminded once.
pub async fn send(today: Date) -> laravel::Result<usize> {
    let until = today.checked_add(Academy::current().reminder_days.days())?;

    let upcoming = Installment::query()
        .filter(Installment::is_open())
        .filter(Installment::due_on.between(today, until))
        .filter(Installment::reminded_at.is_null())
        .order_by(Installment::id.asc())
        .get()
        .await?;

    let mut sent = 0;

    for mut installment in upcoming {
        if installment.open_cents() == 0 {
            continue;
        }

        let invoice = Invoice::find_or_fail(installment.invoice_id).await?;
        let enrolment = Enrolment::find_or_fail(invoice.enrolment_id).await?;
        let student = Student::find_or_fail(enrolment.student_id).await?;

        if !enrolment.is_active() {
            continue;
        }

        if let Some(phone) = &student.phone {
            sms::to(phone.as_str())
                .send(format!(
                    "Marazin Academy: your instalment of {} for invoice {} is due on {}.",
                    super::lkr(installment.open_cents()),
                    invoice.number,
                    installment.due_on.strftime("%-d %B %Y"),
                ))
                .await?;
            sent += 1;
        }

        update!(installment {
            reminded_at: laravel::now()
        })
        .await?;
    }

    Ok(sent)
}
