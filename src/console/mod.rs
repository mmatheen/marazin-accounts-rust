mod inspire;
mod zoho_import;

use laravel::schedule::{self, Schedule};

use crate::actions::billing;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();

    // 00:30 UTC is 06:00 in Sri Lanka...
    schedule.call(raise_recurring_invoices).daily_at("00:30");
    schedule.call(remind_overdue_invoices).daily_at("03:30");
}

async fn raise_recurring_invoices() -> laravel::Result<()> {
    billing::generate_due(sri_lanka_today()?).await.map(drop)
}

async fn remind_overdue_invoices() -> laravel::Result<()> {
    billing::remind_overdue(sri_lanka_today()?).await.map(drop)
}

fn sri_lanka_today() -> laravel::Result<laravel::time::civil::Date> {
    Ok(laravel::now().in_tz("Asia/Colombo")?.date())
}
