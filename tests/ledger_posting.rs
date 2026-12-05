use app::actions::ledger::{self, BalanceFilter, LedgerError, Line, Posting};
use app::models::{Account, AccountMapping, Basis, BusinessUnit, JournalEntry, Location};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};

async fn unit(code: &str) -> u64 {
    BusinessUnit::query()
        .filter(BusinessUnit::code.eq(code))
        .value(BusinessUnit::id)
        .await
        .unwrap()
        .expect("seeded unit")
}

async fn online() -> u64 {
    Location::query()
        .filter(Location::name.eq("Online"))
        .value(Location::id)
        .await
        .unwrap()
        .expect("seeded location")
}

async fn invoice(business_unit_id: u64, date: Date, cents: i64) -> Posting {
    Posting::new(business_unit_id, online().await, date, "test_invoice", "Invoice")
        .line(Line::debit("billing.receivables", cents))
        .line(Line::credit("billing.revenue.project", cents))
}

fn balance_of(rows: &[ledger::AccountBalance], code: &str) -> i64 {
    rows.iter()
        .find(|row| row.code == code)
        .map_or(0, ledger::AccountBalance::balance_cents)
}

#[laravel::test]
async fn a_balanced_posting_is_numbered_per_unit(_app: Application) -> laravel::Result<()> {
    let academy = unit("MA").await;
    let software = unit("SW").await;

    let first = ledger::post(invoice(software, date(2027, 4, 2), 10_000).await).await?;
    let second = ledger::post(invoice(software, date(2027, 4, 3), 5_000).await).await?;
    let other = ledger::post(invoice(academy, date(2027, 4, 3), 5_000).await).await?;

    assert_eq!(first.number.as_deref(), Some("SW-JV-0001"));
    assert_eq!(second.number.as_deref(), Some("SW-JV-0002"));
    assert_eq!(other.number.as_deref(), Some("MA-JV-0001"));

    let lines = first.lines().get().await?;
    let receivables = Account::by_code("1300").await?;
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].account_id, receivables.id);
    assert_eq!(lines[0].debit_cents, 10_000);

    Ok(())
}

#[laravel::test]
async fn unbalanced_or_malformed_postings_are_refused(_app: Application) -> laravel::Result<()> {
    let software = unit("SW").await;
    let location = online().await;
    let base = || Posting::new(software, location, date(2027, 4, 2), "test", "Bad");

    let unbalanced = base()
        .line(Line::debit("billing.receivables", 100))
        .line(Line::credit("billing.revenue.project", 90));
    let error = ledger::post(unbalanced).await.unwrap_err();
    assert!(matches!(
        error.downcast_ref::<LedgerError>(),
        Some(LedgerError::Unbalanced {
            debits: 100,
            credits: 90
        })
    ));

    let single = base().line(Line::debit("billing.receivables", 100));
    assert!(ledger::post(single).await.is_err());

    let zero = base()
        .line(Line::debit("billing.receivables", 0))
        .line(Line::credit("billing.revenue.project", 0));
    assert!(ledger::post(zero).await.is_err());

    let unmapped = base()
        .line(Line::debit("nothing.here", 100))
        .line(Line::credit("billing.revenue.project", 100));
    let error = ledger::post(unmapped).await.unwrap_err();
    assert!(matches!(
        error.downcast_ref::<LedgerError>(),
        Some(LedgerError::UnmappedKey { .. })
    ));
    assert_eq!(error.status(), StatusCode::UNPROCESSABLE_ENTITY);

    assert_eq!(JournalEntry::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn reposting_the_same_source_returns_the_first_entry(_app: Application) -> laravel::Result<()> {
    let software = unit("SW").await;

    let first = ledger::post(invoice(software, date(2027, 4, 2), 100).await.source_id(7)).await?;
    let again = ledger::post(invoice(software, date(2027, 4, 2), 100).await.source_id(7)).await?;
    let cash = ledger::post(
        invoice(software, date(2027, 4, 2), 100)
            .await
            .source_id(7)
            .basis(Basis::Cash),
    )
    .await?;

    assert_eq!(first.id, again.id);
    assert_ne!(first.id, cash.id);
    assert_eq!(JournalEntry::query().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn closed_periods_refuse_postings_until_reopened(_app: Application) -> laravel::Result<()> {
    let software = unit("SW").await;
    ledger::close_period(software, date(2027, 4, 1), None).await?;

    let error = ledger::post(invoice(software, date(2027, 4, 30), 100).await)
        .await
        .unwrap_err();
    assert!(matches!(
        error.downcast_ref::<LedgerError>(),
        Some(LedgerError::PeriodClosed(_))
    ));

    ledger::post(invoice(unit("MA").await, date(2027, 4, 30), 100).await).await?;
    ledger::post(invoice(software, date(2027, 5, 1), 100).await).await?;

    ledger::reopen_period(software, date(2027, 4, 15)).await?;
    ledger::post(invoice(software, date(2027, 4, 30), 100).await).await?;

    Ok(())
}

#[laravel::test]
async fn closing_a_year_closes_april_to_march(_app: Application) -> laravel::Result<()> {
    let software = unit("SW").await;

    let periods = ledger::close_year(software, date(2028, 1, 15), None).await?;

    assert_eq!(periods.len(), 12);
    assert_eq!(periods[0].starts_on, date(2027, 4, 1));
    assert_eq!(periods[11].starts_on, date(2028, 3, 1));
    assert!(
        ledger::post(invoice(software, date(2028, 3, 31), 100).await)
            .await
            .is_err()
    );
    assert!(
        ledger::post(invoice(software, date(2028, 4, 1), 100).await)
            .await
            .is_ok()
    );

    Ok(())
}

#[laravel::test]
async fn reversing_an_entry_cancels_it(_app: Application) -> laravel::Result<()> {
    let software = unit("SW").await;
    let entry = ledger::post(invoice(software, date(2027, 4, 2), 2_500).await).await?;

    let reversal = ledger::reverse(&entry, date(2027, 4, 5), "Raised in error").await?;
    let again = ledger::reverse(&entry, date(2027, 4, 6), "Raised in error").await?;

    assert_eq!(reversal.id, again.id);
    assert_eq!(reversal.reversal_of_id, Some(entry.id));

    let rows = ledger::trial_balance(&BalanceFilter::as_of(date(2027, 4, 30)).unit(software)).await?;
    assert_eq!(balance_of(&rows, "1300"), 0);
    assert_eq!(balance_of(&rows, "4200"), 0);

    Ok(())
}

#[laravel::test]
async fn cash_and_accrual_reports_read_their_own_entries(_app: Application) -> laravel::Result<()> {
    let software = unit("SW").await;
    let location = online().await;
    let bank = Account::by_code("1200").await?;

    ledger::post(invoice(software, date(2027, 4, 2), 10_000).await.basis(Basis::Accrual)).await?;
    ledger::post(
        Posting::new(software, location, date(2027, 4, 20), "test_payment", "Paid")
            .basis(Basis::Accrual)
            .line(Line::debit(&bank, 4_000))
            .line(Line::credit("billing.receivables", 4_000)),
    )
    .await?;
    ledger::post(
        Posting::new(software, location, date(2027, 4, 20), "test_payment", "Paid")
            .basis(Basis::Cash)
            .line(Line::debit(&bank, 4_000))
            .line(Line::credit("billing.revenue.project", 4_000)),
    )
    .await?;

    let filter = BalanceFilter::as_of(date(2027, 4, 30)).unit(software);
    let accrual = ledger::trial_balance(&filter).await?;
    let cash = ledger::trial_balance(&filter.clone().basis(Basis::Cash)).await?;

    assert_eq!(balance_of(&accrual, "4200"), 10_000);
    assert_eq!(balance_of(&accrual, "1300"), 6_000);
    assert_eq!(balance_of(&accrual, "1200"), 4_000);
    assert_eq!(balance_of(&cash, "4200"), 4_000);
    assert_eq!(balance_of(&cash, "1300"), 0);
    assert_eq!(balance_of(&cash, "1200"), 4_000);

    Ok(())
}

#[laravel::test]
async fn the_consolidated_view_drops_inter_unit_balances(_app: Application) -> laravel::Result<()> {
    let academy = unit("MA").await;
    let software = unit("SW").await;
    let location = online().await;
    let bank = Account::by_code("1200").await?;

    ledger::post(
        Posting::new(software, location, date(2027, 4, 2), "test_transfer", "Lend")
            .line(Line::debit("ledger.due_from_unit", 50_000).counterparty_unit(academy))
            .line(Line::credit(&bank, 50_000)),
    )
    .await?;
    ledger::post(
        Posting::new(academy, location, date(2027, 4, 2), "test_transfer", "Borrow")
            .line(Line::debit(&bank, 50_000))
            .line(Line::credit("ledger.due_to_unit", 50_000).counterparty_unit(software)),
    )
    .await?;

    let as_of = BalanceFilter::as_of(date(2027, 4, 30));
    let lender = ledger::trial_balance(&as_of.clone().unit(software)).await?;
    let company = ledger::trial_balance(&as_of).await?;

    assert_eq!(balance_of(&lender, "1350"), 50_000);
    assert!(company.iter().all(|row| row.code != "1350" && row.code != "2350"));
    assert_eq!(balance_of(&company, "1200"), 0);

    Ok(())
}

#[laravel::test]
async fn unit_mappings_and_unit_accounts_are_respected(_app: Application) -> laravel::Result<()> {
    let academy = unit("MA").await;
    let software = unit("SW").await;
    let location = online().await;

    let academy_only = create!(Account::factory() { business_unit_id: academy }).await?;
    create!(AccountMapping {
        key: "billing.revenue.project",
        business_unit_id: academy,
        account_id: academy_only.id,
    })
    .await?;

    let entry = ledger::post(invoice(academy, date(2027, 4, 2), 100).await).await?;
    let lines = entry.lines().get().await?;
    assert_eq!(lines[1].account_id, academy_only.id);

    let elsewhere = Posting::new(software, location, date(2027, 4, 2), "test", "Wrong unit")
        .line(Line::debit(&academy_only, 100))
        .line(Line::credit("billing.receivables", 100));
    let error = ledger::post(elsewhere).await.unwrap_err();
    assert!(matches!(
        error.downcast_ref::<LedgerError>(),
        Some(LedgerError::UnusableAccount(_))
    ));

    Ok(())
}

#[laravel::test]
async fn drafts_are_left_out_until_published(_app: Application) -> laravel::Result<()> {
    let software = unit("SW").await;
    let filter = BalanceFilter::as_of(date(2027, 4, 30)).unit(software);

    let draft = ledger::draft(invoice(software, date(2027, 4, 2), 700).await).await?;
    assert_eq!(draft.number, None);
    assert_eq!(balance_of(&ledger::trial_balance(&filter).await?, "1300"), 0);

    let posted = ledger::publish(draft).await?;
    assert_eq!(posted.number.as_deref(), Some("SW-JV-0001"));
    assert_eq!(balance_of(&ledger::trial_balance(&filter).await?, "1300"), 700);

    assert!(ledger::publish(posted).await.is_err());

    Ok(())
}

#[laravel::test]
async fn account_lines_carry_a_running_balance(_app: Application) -> laravel::Result<()> {
    let software = unit("SW").await;
    let receivables = Account::by_code("1300").await?;

    ledger::post(invoice(software, date(2027, 3, 30), 1_000).await).await?;
    ledger::post(invoice(software, date(2027, 4, 2), 200).await).await?;
    ledger::post(invoice(software, date(2027, 4, 9), 300).await).await?;

    let filter = BalanceFilter::as_of(date(2027, 4, 30))
        .unit(software)
        .from(date(2027, 4, 1));
    let (opening, lines) = ledger::account_lines(receivables.id, &filter).await?;

    assert_eq!(opening, 1_000);
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[1].running_balance_cents, 1_500);

    Ok(())
}

#[laravel::test]
async fn cost_centres_are_found_or_created_per_record(_app: Application) -> laravel::Result<()> {
    let academy = unit("MA").await;

    let first = ledger::cost_centre_for(academy, "batch", 42, "Batch 42").await?;
    let again = ledger::cost_centre_for(academy, "batch", 42, "Batch 42").await?;

    assert_eq!(first.id, again.id);
    assert_eq!(first.reference_type.as_deref(), Some("batch"));

    Ok(())
}
