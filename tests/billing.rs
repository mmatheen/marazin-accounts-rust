// Amounts are written as rupees_cents, e.g. 120_000_00...
#![allow(clippy::inconsistent_digit_grouping)]

use app::actions::billing::{self, Allocation, InvoiceDraft, LineInput, PaymentInput, QuotationDraft};
use app::actions::ledger::{self, AccountBalance, BalanceFilter};
use app::approvals;
use app::events::{InvoiceIssued, InvoiceOverdue};
use app::models::{
    Account, ApprovalRequest, Basis, BusinessUnit, Client, ClientRefund, Frequency, Invoice, InvoiceStatus,
    InvoiceType, Location, Project, Quotation, QuotationStatus, RecurringInvoice, RefundStatus, Role, RoleAssignment,
    TemplateLine, User,
};
use laravel::db::Json;
use laravel::event;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

struct Fixture {
    unit: u64,
    location: u64,
    client: Client,
    bank: Account,
}

async fn fixture() -> Fixture {
    let unit = BusinessUnit::first_where(BusinessUnit::code.eq("SW"))
        .await
        .unwrap()
        .unwrap()
        .id;
    let location = Location::first_where(Location::name.eq("Online"))
        .await
        .unwrap()
        .unwrap()
        .id;
    let client = create!(Client::factory() { business_unit_id: unit, credit_days: 14 })
        .await
        .unwrap();
    let bank = Account::by_code("1200").await.unwrap();

    Fixture {
        unit,
        location,
        client,
        bank,
    }
}

fn line(description: &str, quantity: &str, unit_price_cents: i64) -> LineInput {
    LineInput {
        description: description.into(),
        quantity: quantity.parse().unwrap(),
        unit_price_cents,
        account_id: None,
    }
}

fn draft(f: &Fixture, lines: Vec<LineInput>, discount_cents: i64) -> InvoiceDraft {
    InvoiceDraft {
        business_unit_id: f.unit,
        location_id: f.location,
        client_id: f.client.id,
        project_id: None,
        invoice_type: InvoiceType::Milestone,
        issued_on: date(2027, 4, 1),
        due_on: None,
        discount_cents,
        notes: None,
        lines,
        quotation_id: None,
        recurring_invoice_id: None,
        created_by_id: None,
    }
}

async fn issued(f: &Fixture, cents: i64) -> Invoice {
    let invoice = billing::create_invoice(draft(f, vec![line("Website build", "1", cents)], 0))
        .await
        .unwrap();
    billing::issue(invoice).await.unwrap()
}

fn payment(f: &Fixture, amount_cents: i64, allocations: Vec<Allocation>) -> PaymentInput {
    PaymentInput {
        business_unit_id: f.unit,
        location_id: f.location,
        client_id: f.client.id,
        account_id: f.bank.id,
        received_on: date(2027, 4, 10),
        amount_cents,
        method: "bank_transfer".into(),
        reference: None,
        allocations,
        created_by_id: None,
    }
}

async fn balances(f: &Fixture, basis: Basis) -> Vec<AccountBalance> {
    ledger::trial_balance(&BalanceFilter::as_of(date(2027, 6, 30)).unit(f.unit).basis(basis))
        .await
        .unwrap()
}

fn balance(rows: &[AccountBalance], code: &str) -> i64 {
    rows.iter()
        .find(|row| row.code == code)
        .map_or(0, AccountBalance::balance_cents)
}

#[laravel::test]
async fn issuing_an_invoice_numbers_it_and_posts_receivables(_app: Application) -> laravel::Result<()> {
    let f = fixture().await;
    let events = event::fake();

    let invoice = billing::create_invoice(draft(
        &f,
        vec![line("Design", "2", 25_000_00), line("Hosting setup", "1.5", 1_000_00)],
        1_500_00,
    ))
    .await?;
    assert_eq!(invoice.total_cents, 50_000_00);
    assert_eq!(invoice.due_on, date(2027, 4, 15));
    assert!(balances(&f, Basis::Accrual).await.is_empty());

    let invoice = billing::issue(invoice).await?;

    assert_eq!(invoice.number.as_deref(), Some("SW-INV-0001"));
    assert_eq!(invoice.status, InvoiceStatus::Issued);
    events.assert_dispatched::<InvoiceIssued>();

    let accrual = balances(&f, Basis::Accrual).await;
    assert_eq!(balance(&accrual, "1300"), 50_000_00);
    assert_eq!(balance(&accrual, "4200"), 51_500_00);
    assert_eq!(balance(&accrual, "4950"), -1_500_00);
    assert!(balances(&f, Basis::Cash).await.is_empty());

    assert!(billing::issue(invoice).await.is_err());

    Ok(())
}

#[laravel::test]
async fn payments_settle_invoices_on_both_bases(_app: Application) -> laravel::Result<()> {
    let f = fixture().await;
    let first = issued(&f, 10_000_00).await;
    let second = issued(&f, 6_000_00).await;

    let receipt = billing::receive(payment(
        &f,
        13_000_00,
        vec![
            Allocation {
                invoice_id: first.id,
                amount_cents: 10_000_00,
            },
            Allocation {
                invoice_id: second.id,
                amount_cents: 2_000_00,
            },
        ],
    ))
    .await?;
    assert_eq!(receipt.number, "SW-RCT-0001");

    let first = first.fresh().await?.unwrap();
    let second = second.fresh().await?.unwrap();
    assert_eq!(first.status, InvoiceStatus::Paid);
    assert_eq!(second.status, InvoiceStatus::PartiallyPaid);
    assert_eq!(second.outstanding_cents(), 4_000_00);

    let accrual = balances(&f, Basis::Accrual).await;
    assert_eq!(balance(&accrual, "1200"), 13_000_00);
    assert_eq!(balance(&accrual, "1300"), 4_000_00);
    assert_eq!(balance(&accrual, "2210"), 1_000_00);
    assert_eq!(balance(&accrual, "4200"), 16_000_00);

    let cash = balances(&f, Basis::Cash).await;
    assert_eq!(balance(&cash, "1200"), 13_000_00);
    assert_eq!(balance(&cash, "4200"), 12_000_00);
    assert_eq!(balance(&cash, "2210"), 1_000_00);
    assert_eq!(balance(&cash, "1300"), 0);

    let too_much = billing::receive(payment(
        &f,
        5_000_00,
        vec![Allocation {
            invoice_id: second.id,
            amount_cents: 5_000_00,
        }],
    ))
    .await;
    assert!(too_much.is_err());

    Ok(())
}

#[laravel::test]
async fn cash_revenue_follows_the_invoices_discount(_app: Application) -> laravel::Result<()> {
    let f = fixture().await;
    let invoice = billing::create_invoice(draft(&f, vec![line("Build", "1", 1_000_00)], 100_00)).await?;
    let invoice = billing::issue(invoice).await?;

    billing::receive(payment(
        &f,
        900_00,
        vec![Allocation {
            invoice_id: invoice.id,
            amount_cents: 900_00,
        }],
    ))
    .await?;

    let cash = balances(&f, Basis::Cash).await;
    assert_eq!(balance(&cash, "4200"), 1_000_00);
    assert_eq!(balance(&cash, "4950"), -100_00);

    Ok(())
}

#[laravel::test]
async fn credit_notes_and_approved_refunds(_app: Application) -> laravel::Result<()> {
    let f = fixture().await;
    let invoice = issued(&f, 10_000_00).await;
    billing::receive(payment(
        &f,
        10_000_00,
        vec![Allocation {
            invoice_id: invoice.id,
            amount_cents: 10_000_00,
        }],
    ))
    .await?;

    let note = billing::credit(
        invoice.fresh().await?.unwrap(),
        2_500_00,
        date(2027, 4, 20),
        "Scope cut",
        None,
    )
    .await?;
    assert_eq!(note.number, "SW-CN-0001");
    let invoice = invoice.fresh().await?.unwrap();
    assert_eq!(invoice.outstanding_cents(), -2_500_00);

    let unit_role = Role::first_where(Role::name.eq("Accounts executive")).await?.unwrap();
    let clerk = User::factory().create().await?;
    create!(RoleAssignment {
        user_id: clerk.id,
        role_id: unit_role.id,
        business_unit_id: f.unit
    })
    .await?;

    assert!(
        billing::request_refund(&clerk, &invoice, f.bank.id, 3_000_00, date(2027, 4, 22), "Too much")
            .await
            .is_err()
    );

    let refund = billing::request_refund(&clerk, &invoice, f.bank.id, 2_500_00, date(2027, 4, 22), "Scope cut").await?;
    let refund = ClientRefund::find_or_fail(refund.id).await?;
    assert_eq!(refund.status, RefundStatus::Paid);

    let invoice = invoice.fresh().await?.unwrap();
    assert_eq!(invoice.outstanding_cents(), 0);

    let accrual = balances(&f, Basis::Accrual).await;
    assert_eq!(balance(&accrual, "4200"), 7_500_00);
    assert_eq!(balance(&accrual, "1300"), 0);
    assert_eq!(balance(&accrual, "1200"), 7_500_00);

    let cash = balances(&f, Basis::Cash).await;
    assert_eq!(balance(&cash, "4200"), 7_500_00);
    assert_eq!(balance(&cash, "1200"), 7_500_00);

    Ok(())
}

#[laravel::test]
async fn refunds_wait_for_approval(_app: Application) -> laravel::Result<()> {
    let f = fixture().await;
    let finance_role = Role::first_where(Role::name.eq("Head of Finance")).await?.unwrap();
    let rule = create!(app::models::ApprovalRule {
        transaction_type: app::models::TransactionType::Refund,
        business_unit_id: f.unit,
        min_amount: Decimal::from(0),
        is_active: true,
    })
    .await?;
    create!(app::models::ApprovalRuleLevel {
        approval_rule_id: rule.id,
        level: 1,
        role_id: finance_role.id
    })
    .await?;
    let clerk = User::factory().create().await?;
    let finance = User::factory().create().await?;
    create!(RoleAssignment {
        user_id: finance.id,
        role_id: finance_role.id
    })
    .await?;

    let invoice = issued(&f, 1_000_00).await;
    billing::receive(payment(
        &f,
        1_000_00,
        vec![Allocation {
            invoice_id: invoice.id,
            amount_cents: 1_000_00,
        }],
    ))
    .await?;
    let invoice = billing::credit(
        invoice.fresh().await?.unwrap(),
        1_000_00,
        date(2027, 4, 20),
        "Cancelled",
        None,
    )
    .await
    .map(|_| invoice)?;
    let invoice = invoice.fresh().await?.unwrap();

    let refund = billing::request_refund(&clerk, &invoice, f.bank.id, 1_000_00, date(2027, 4, 22), "Cancelled").await?;
    assert_eq!(refund.status, RefundStatus::Requested);
    assert_eq!(balance(&balances(&f, Basis::Accrual).await, "1200"), 1_000_00);

    let request = ApprovalRequest::first_where(ApprovalRequest::subject_type.eq("client_refund"))
        .await?
        .unwrap();
    approvals::approve(&finance, request.id).await?;

    assert_eq!(refund.fresh().await?.unwrap().status, RefundStatus::Paid);
    assert_eq!(balance(&balances(&f, Basis::Accrual).await, "1200"), 0);

    Ok(())
}

#[laravel::test]
async fn unpaid_invoices_can_be_voided(_app: Application) -> laravel::Result<()> {
    let f = fixture().await;
    let invoice = issued(&f, 1_000_00).await;

    let invoice = billing::void(invoice, date(2027, 4, 3)).await?;

    assert_eq!(invoice.status, InvoiceStatus::Void);
    assert_eq!(balance(&balances(&f, Basis::Accrual).await, "1300"), 0);

    let paid = issued(&f, 1_000_00).await;
    billing::receive(payment(
        &f,
        100_00,
        vec![Allocation {
            invoice_id: paid.id,
            amount_cents: 100_00,
        }],
    ))
    .await?;
    assert!(
        billing::void(paid.fresh().await?.unwrap(), date(2027, 4, 3))
            .await
            .is_err()
    );

    Ok(())
}

#[laravel::test]
async fn approved_quotations_become_an_invoice_and_a_project(_app: Application) -> laravel::Result<()> {
    let f = fixture().await;
    let clerk = User::factory().create().await?;

    let quotation = billing::create_quotation(QuotationDraft {
        business_unit_id: f.unit,
        client_id: f.client.id,
        issued_on: date(2027, 4, 1),
        valid_until: Some(date(2027, 4, 30)),
        project_name: Some("Billshop app".into()),
        notes: None,
        discount_cents: 0,
        lines: vec![line("App build", "1", 300_000_00)],
        created_by_id: Some(clerk.id),
    })
    .await?;
    assert_eq!(quotation.number, "SW-QT-0001");

    assert!(
        billing::convert(quotation.clone(), f.location, date(2027, 4, 5), None)
            .await
            .is_err()
    );

    billing::submit(&clerk, quotation.clone()).await?;
    let quotation = Quotation::find_or_fail(quotation.id).await?;
    assert_eq!(quotation.status, QuotationStatus::Approved);

    let invoice = billing::convert(quotation.clone(), f.location, date(2027, 4, 5), None).await?;
    let project = Project::find_or_fail(invoice.project_id.unwrap()).await?;
    assert_eq!(project.name, "Billshop app");
    assert_eq!(invoice.total_cents, 300_000_00);
    assert_eq!(invoice.status, InvoiceStatus::Draft);
    assert_eq!(quotation.fresh().await?.unwrap().status, QuotationStatus::Converted);

    let invoice = billing::issue(invoice).await?;
    let lines = ledger::account_lines(
        Account::by_code("4200").await?.id,
        &BalanceFilter::as_of(date(2027, 4, 30)).unit(f.unit),
    )
    .await?;
    assert_eq!(lines.1.len(), 1);
    let entry_lines = app::models::JournalEntry::find_or_fail(invoice.journal_entry_id.unwrap())
        .await?
        .lines()
        .get()
        .await?;
    assert!(
        entry_lines
            .iter()
            .all(|line| line.cost_centre_id == project.cost_centre_id)
    );

    Ok(())
}

#[laravel::test]
async fn recurring_schedules_raise_drafts_or_issue_and_catch_up(_app: Application) -> laravel::Result<()> {
    let f = fixture().await;
    let lines = Json(vec![TemplateLine {
        description: "Hosting".into(),
        quantity: Decimal::from(1),
        unit_price_cents: 5_000_00,
        account_id: None,
    }]);

    let hosting = create!(RecurringInvoice {
        business_unit_id: f.unit,
        location_id: f.location,
        client_id: f.client.id,
        name: "Hosting",
        frequency: Frequency::Monthly,
        next_run_on: date(2027, 4, 1),
        auto_issue: true,
        lines: lines.clone(),
    })
    .await?;
    let amc = create!(RecurringInvoice {
        business_unit_id: f.unit,
        location_id: f.location,
        client_id: f.client.id,
        name: "AMC",
        frequency: Frequency::Yearly,
        next_run_on: date(2027, 6, 1),
        ends_on: date(2027, 5, 31),
        lines,
    })
    .await?;

    let raised = billing::generate_due(date(2027, 6, 15)).await?;

    let hosting_invoices: Vec<_> = raised
        .iter()
        .filter(|i| i.recurring_invoice_id == Some(hosting.id))
        .collect();
    assert_eq!(hosting_invoices.len(), 3);
    assert!(hosting_invoices.iter().all(|i| i.status == InvoiceStatus::Issued));
    assert_eq!(hosting.fresh().await?.unwrap().next_run_on, date(2027, 7, 1));

    assert!(raised.iter().all(|i| i.recurring_invoice_id != Some(amc.id)));
    assert!(!amc.fresh().await?.unwrap().is_active);

    assert!(billing::generate_due(date(2027, 6, 15)).await?.is_empty());
    assert_eq!(balance(&balances(&f, Basis::Accrual).await, "4220"), 15_000_00);

    Ok(())
}

#[laravel::test]
async fn overdue_invoices_are_reminded_weekly(app: Application) -> laravel::Result<()> {
    let f = fixture().await;
    let events = event::fake();
    let invoice = issued(&f, 1_000_00).await;

    assert!(billing::remind_overdue(date(2027, 4, 15)).await?.is_empty());
    assert_eq!(billing::remind_overdue(date(2027, 4, 16)).await?, vec![invoice.id]);
    assert!(billing::remind_overdue(date(2027, 4, 17)).await?.is_empty());

    app.travel(8.days());
    assert_eq!(billing::remind_overdue(date(2027, 4, 24)).await?, vec![invoice.id]);
    events.assert_dispatched_times::<InvoiceOverdue>(2);

    Ok(())
}

#[laravel::test]
async fn statements_run_a_balance_from_the_opening(_app: Application) -> laravel::Result<()> {
    let f = fixture().await;
    let first = issued(&f, 1_000_00).await;
    issued(&f, 500_00).await;
    billing::receive(payment(
        &f,
        1_200_00,
        vec![Allocation {
            invoice_id: first.id,
            amount_cents: 1_000_00,
        }],
    ))
    .await?;

    let statement = billing::statement(f.client.clone(), date(2027, 4, 5), date(2027, 4, 30)).await?;

    assert_eq!(statement.opening_balance_cents, 1_500_00);
    assert_eq!(statement.rows.len(), 1);
    assert_eq!(statement.rows[0].kind, "payment");
    assert_eq!(statement.closing_balance_cents, 300_00);

    Ok(())
}
