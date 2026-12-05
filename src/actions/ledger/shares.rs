use std::collections::BTreeMap;

use super::Line;
use crate::models::JournalLine;

/// Splits `cents` across the accounts an accrual entry posted to, other than its control account
/// (receivables or payables), in proportion to their net amounts and in the same direction.
/// This is how a payment's cash-basis entry recognises the revenue or expense it settles.
pub async fn proportional_lines(
    journal_entry_id: u64,
    control_account_id: u64,
    cents: i64,
) -> laravel::Result<Vec<Line>> {
    let lines = JournalLine::query()
        .filter(JournalLine::journal_entry_id.eq(journal_entry_id))
        .filter(JournalLine::account_id.ne(control_account_id))
        .order_by(JournalLine::id)
        .get()
        .await?;

    let mut nets: BTreeMap<(u64, Option<u64>), i64> = BTreeMap::new();
    for line in &lines {
        *nets.entry((line.account_id, line.cost_centre_id)).or_default() += line.credit_cents - line.debit_cents;
    }
    nets.retain(|_, net| *net != 0);

    let total: i64 = nets.values().sum();
    if total == 0 || cents == 0 {
        return Ok(Vec::new());
    }

    let mut shares: Vec<((u64, Option<u64>), i64)> = nets
        .iter()
        .map(|(key, net)| (*key, (i128::from(cents) * i128::from(*net) / i128::from(total)) as i64))
        .collect();

    let remainder = cents - shares.iter().map(|(_, share)| share).sum::<i64>();
    if let Some(largest) = shares.iter_mut().max_by_key(|(key, _)| nets[key].abs()) {
        largest.1 += remainder;
    }

    let main_is_credit = total > 0;

    Ok(shares
        .into_iter()
        .filter(|(_, share)| *share != 0)
        .map(|((account_id, cost_centre_id), share)| {
            let line = if (share > 0) == main_is_credit {
                Line::credit(account_id, share.abs())
            } else {
                Line::debit(account_id, share.abs())
            };
            line.cost_centre(cost_centre_id)
        })
        .collect())
}
