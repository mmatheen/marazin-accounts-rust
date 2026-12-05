use laravel::console::{Console, command};
use laravel::time::civil::Date;

use crate::actions::academy::{installments, reminders, revenue};

/// Put Academy instalments that have fallen due on the books...
#[command("academy:post-due")]
pub async fn post_due(console: &mut Console, on: Option<Date>) -> laravel::Result<()> {
    let posted = installments::post_all_due(on.unwrap_or_else(laravel::time::today)).await?;

    console.line(format!("Posted {posted} instalments."));

    Ok(())
}

/// Recognise Academy course revenue through a date (today by default)...
#[command("academy:recognise-revenue")]
pub async fn recognise_revenue(console: &mut Console, through: Option<Date>) -> laravel::Result<()> {
    let recognised = revenue::recognise_all(through.unwrap_or_else(laravel::time::today)).await?;

    console.line(format!(
        "Recognised {} of revenue.",
        crate::actions::academy::lkr(recognised)
    ));

    Ok(())
}

/// Text students whose instalment is coming up...
#[command("academy:send-reminders")]
pub async fn send_reminders(console: &mut Console) -> laravel::Result<()> {
    let sent = reminders::send(laravel::time::today()).await?;

    console.line(format!("Sent {sent} reminders."));

    Ok(())
}
