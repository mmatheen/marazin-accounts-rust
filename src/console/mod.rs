mod academy;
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
    schedule.call(post_recurring_journals).daily_at("00:45");
    schedule.command("academy:post-due").daily_at("00:30");
    schedule.command("academy:recognise-revenue").daily_at("01:00");
    // The scheduler runs in UTC; this is 09:00 in Sri Lanka...
    schedule.command("academy:send-reminders").daily_at("03:30");
}

async fn raise_recurring_invoices() -> laravel::Result<()> {
    billing::generate_due(sri_lanka_today()?).await.map(drop)
}

async fn post_recurring_journals() -> laravel::Result<()> {
    crate::actions::ledger::run_due_journals(sri_lanka_today()?)
        .await
        .map(drop)
}

async fn remind_overdue_invoices() -> laravel::Result<()> {
    billing::remind_overdue(sri_lanka_today()?).await.map(drop)
}

fn sri_lanka_today() -> laravel::Result<laravel::time::civil::Date> {
    Ok(laravel::now().in_tz("Asia/Colombo")?.date())
}
