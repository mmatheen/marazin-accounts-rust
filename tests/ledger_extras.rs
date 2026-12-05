// Amounts are written as rupees_cents, e.g. 120_000_00...
#![allow(clippy::inconsistent_digit_grouping)]

use app::actions::billing::{self, InvoiceDraft, LineInput};
use app::actions::ledger::{self, AccountBalance, BalanceFilter, OpeningLine, RecurringDraft};
use app::approvals;
use app::models::{
    Account, ApprovalRule, ApprovalRuleLevel, Basis, BusinessUnit, Client, Frequency, InvoiceType, JournalTemplateLine,
    Location, RecurringJournalStatus, Role, RoleAssignment, TaxSetting, TransactionType, User,
};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

async fn unit() -> u64 {
    BusinessUnit::first_where(BusinessUnit::code.eq("SW"))
        .await
        .unwrap()
        .unwrap()
        .id
}

async fn location() -> u64 {
    Location::first_where(Location::name.eq("Online"))
        .await
        .unwrap()
        .unwrap()
        .id
}

async fn id(code: &str) -> u64 {
    Account::by_code(code).await.unwrap().id
}

async fn balances(unit: u64) -> Vec<AccountBalance> {
    ledger::trial_balance(
        &BalanceFilter::as_of(date(2027, 12, 31))
            .unit(unit)
            .basis(Basis::Accrual),
    )
    .await
    .unwrap()
}

fn balance(rows: &[AccountBalance], code: &str) -> i64 {
    rows.iter()
        .find(|row| row.code == code)
        .map_or(0, AccountBalance::balance_cents)
}

fn template(account_id: u64, debit_cents: i64, credit_cents: i64) -> JournalTemplateLine {
    JournalTemplateLine {
        account_id,
        debit_cents,
        credit_cents,
        cost_centre_id: None,
        description: None,
    }
}

#[laravel::test]
async fn recurring_journals_post_each_run_once_approved(_app: Application) -> laravel::Result<()> {
    let unit = unit().await;
    let finance_role = Role::first_where(Role::name.eq("Head of Finance")).await?.unwrap();
    let rule = create!(ApprovalRule {
        transaction_type: TransactionType::ManualJournal,
        business_unit_id: unit,
        min_amount: Decimal::from(0),
        is_active: true,
    })
    .await?;
    create!(ApprovalRuleLevel {
        approval_rule_id: rule.id,
        level: 1,
        role_id: finance_role.id
    })
    .await?;
    let finance = User::factory().create().await?;
    create!(RoleAssignment {
        user_id: finance.id,
        role_id: finance_role.id
    })
    .await?;
    let clerk = User::factory().create().await?;

    let draft = RecurringDraft {
        business_unit_id: unit,
        location_id: location().await,
        memo: "Office rent accrual".into(),
        basis: Basis::Accrual,
        frequency: Frequency::Monthly,
        starts_on: date(2027, 4, 30),
        ends_on: Some(date(2027, 6, 30)),
        lines: vec![
            template(id("5400").await, 150_000_00, 0),
            template(id("2100").await, 0, 150_000_00),
        ],
    };

    let unbalanced = RecurringDraft {
        lines: vec![
            template(id("5400").await, 10_00, 0),
            template(id("2100").await, 0, 9_00),
        ],
        ..draft.clone()
    };
    assert!(ledger::create_recurring(&clerk, unbalanced).await.is_err());

    let (journal, request) = ledger::create_recurring(&clerk, draft).await?;
    assert!(ledger::run_due_journals(date(2027, 5, 31)).await?.is_empty());

    approvals::approve(&finance, request.id).await?;
    assert_eq!(journal.fresh().await?.unwrap().status, RecurringJournalStatus::Active);

    assert_eq!(ledger::run_due_journals(date(2027, 5, 31)).await?.len(), 2);
    assert!(ledger::run_due_journals(date(2027, 5, 31)).await?.is_empty());
    assert_eq!(ledger::run_due_journals(date(2027, 8, 31)).await?.len(), 1);
    assert_eq!(journal.fresh().await?.unwrap().status, RecurringJournalStatus::Ended);
    assert_eq!(balance(&balances(unit).await, "5400"), 450_000_00);

    Ok(())
}

#[laravel::test]
async fn opening_balances_post_once_with_the_difference_to_equity(_app: Application) -> laravel::Result<()> {
    let unit = unit().await;
    let lines = vec![
        OpeningLine {
            account_id: id("1300").await,
            debit_cents: 800_000_00,
            credit_cents: 0,
            description: Some("Receivables at cut-over".into()),
        },
        OpeningLine {
            account_id: id("2100").await,
            debit_cents: 0,
            credit_cents: 300_000_00,
            description: None,
        },
    ];

    ledger::post_opening_balances(unit, location().await, date(2027, 3, 31), lines.clone(), None).await?;
    let rows = balances(unit).await;
    assert_eq!(balance(&rows, "1300"), 800_000_00);
    assert_eq!(balance(&rows, "3300"), 500_000_00);

    let again = ledger::post_opening_balances(unit, location().await, date(2027, 3, 31), lines, None).await;
    assert!(again.is_err());

    Ok(())
}

#[laravel::test]
async fn invoices_carry_vat_and_sscl_only_when_switched_on(_app: Application) -> laravel::Result<()> {
    let unit = unit().await;
    let client = create!(Client::factory() { business_unit_id: unit }).await?;
    let draft = || InvoiceDraft {
        business_unit_id: unit,
        location_id: 0,
        client_id: client.id,
        project_id: None,
        invoice_type: InvoiceType::Milestone,
        issued_on: date(2027, 4, 1),
        due_on: None,
        discount_cents: 0,
        notes: None,
        lines: vec![LineInput {
            description: "Build".into(),
            quantity: Decimal::from(1),
            unit_price_cents: 100_000_00,
            account_id: None,
        }],
        quotation_id: None,
        recurring_invoice_id: None,
        created_by_id: None,
    };
    let location = location().await;

    let untaxed = billing::create_invoice(InvoiceDraft {
        location_id: location,
        ..draft()
    })
    .await?;
    assert_eq!((untaxed.tax_cents, untaxed.total_cents), (0, 100_000_00));

    create!(TaxSetting {
        business_unit_id: unit,
        vat_enabled: true,
        vat_rate: "0.18".parse::<Decimal>().unwrap(),
        sscl_enabled: true,
        sscl_rate: "0.025".parse::<Decimal>().unwrap(),
    })
    .await?;
    let taxed = billing::create_invoice(InvoiceDraft {
        location_id: location,
        ..draft()
    })
    .await?;
    // SSCL 2,500.00, then VAT 18% on 102,500.00 = 18,450.00.
    assert_eq!((taxed.tax_cents, taxed.total_cents), (20_950_00, 120_950_00));

    billing::issue(taxed).await?;
    let rows = balances(unit).await;
    assert_eq!(balance(&rows, "2500"), 20_950_00);
    assert_eq!(balance(&rows, "1300"), 120_950_00);

    Ok(())
}

#[laravel::test]
async fn finance_sets_the_tax_switch_and_opening_balances(app: Application) -> laravel::Result<()> {
    let unit = unit().await;
    let clerk = User::factory().create().await?;
    create!(RoleAssignment {
        user_id: clerk.id,
        role_id: Role::first_where(Role::name.eq("Accounts executive"))
            .await?
            .unwrap()
            .id,
        business_unit_id: unit
    })
    .await?;
    let finance = User::factory().create().await?;
    create!(RoleAssignment {
        user_id: finance.id,
        role_id: Role::first_where(Role::name.eq("Head of Finance")).await?.unwrap().id
    })
    .await?;

    app.get(format!("/api/business-units/{unit}/tax-settings"))
        .acting_as(&clerk)
        .await
        .assert_ok()
        .assert_json_path("vat_enabled", false);
    app.patch(format!("/api/business-units/{unit}/tax-settings"))
        .acting_as(&clerk)
        .json(json!({ "vat_enabled": true }))
        .await
        .assert_forbidden();
    app.patch(format!("/api/business-units/{unit}/tax-settings"))
        .acting_as(&finance)
        .json(json!({ "vat_enabled": true, "vat_number": "123456789-7000" }))
        .await
        .assert_ok()
        .assert_json_path("vat_enabled", true);

    app.post("/api/opening-balances")
        .acting_as(&finance)
        .json(json!({
            "business_unit_id": unit,
            "location_id": location().await,
            "as_of": "2027-03-31",
            "lines": [{ "account_id": id("1300").await, "debit_cents": 50_000_00 }],
        }))
        .await
        .assert_created();
    assert_eq!(balance(&balances(unit).await, "3300"), 50_000_00);

    Ok(())
}
