// Amounts are written as rupees_cents, e.g. 120_000_00...
#![allow(clippy::inconsistent_digit_grouping)]

use app::actions::ledger::{self, AccountBalance, BalanceFilter};
use app::actions::purchases::{
    self, BillAllocation, BillDraft, BillLineInput, LineSplit, PurchaseError, VendorPaymentInput,
};
use app::approvals;
use app::models::{
    Account, ApprovalRequest, ApprovalRule, ApprovalRuleLevel, Basis, Bill, BillKind, BillStatus, BusinessUnit,
    Location, Role, RoleAssignment, TransactionType, User, Vendor,
};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

struct Fixture {
    unit: u64,
    other_unit: u64,
    location: u64,
    vendor: Vendor,
    bank: Account,
    clerk: User,
}

async fn fixture() -> Fixture {
    let unit = BusinessUnit::first_where(BusinessUnit::code.eq("SW"))
        .await
        .unwrap()
        .unwrap()
        .id;
    let other_unit = BusinessUnit::first_where(BusinessUnit::code.eq("MA"))
        .await
        .unwrap()
        .unwrap()
        .id;
    let location = Location::first_where(Location::name.eq("Online"))
        .await
        .unwrap()
        .unwrap()
        .id;
    let vendor = create!(Vendor {
        name: "Cloudhost",
        credit_days: 30
    })
    .await
    .unwrap();

    Fixture {
        unit,
        other_unit,
        location,
        vendor,
        bank: Account::by_code("1200").await.unwrap(),
        clerk: User::factory().create().await.unwrap(),
    }
}

async fn account(code: &str) -> u64 {
    Account::by_code(code).await.unwrap().id
}

fn line(account_id: u64, amount_cents: i64) -> BillLineInput {
    BillLineInput {
        business_unit_id: None,
        account_id,
        cost_centre_id: None,
        description: "Hosting".into(),
        amount_cents,
        foreign_amount_cents: None,
    }
}

fn draft(f: &Fixture, kind: BillKind, lines: Vec<BillLineInput>) -> BillDraft {
    BillDraft {
        business_unit_id: f.unit,
        location_id: f.location,
        vendor_id: Some(f.vendor.id),
        kind,
        vendor_reference: Some("INV-77".into()),
        bill_date: date(2027, 4, 5),
        due_on: None,
        currency: "LKR".into(),
        exchange_rate: None,
        paid_from_account_id: (kind == BillKind::Expense).then_some(f.bank.id),
        notes: None,
        lines,
        created_by_id: None,
    }
}

async fn approved(f: &Fixture, bill: Bill) -> Bill {
    purchases::submit(&f.clerk, bill.clone()).await.unwrap();
    bill.fresh().await.unwrap().unwrap()
}

async fn balances(unit: u64, basis: Basis) -> Vec<AccountBalance> {
    ledger::trial_balance(&BalanceFilter::as_of(date(2027, 6, 30)).unit(unit).basis(basis))
        .await
        .unwrap()
}

fn balance(rows: &[AccountBalance], code: &str) -> i64 {
    rows.iter()
        .find(|row| row.code == code)
        .map_or(0, AccountBalance::balance_cents)
}

#[laravel::test]
async fn bills_post_to_payables_and_payments_recognise_cash_expense(_app: Application) -> laravel::Result<()> {
    let f = fixture().await;
    let hosting = account("5310").await;

    let bill = purchases::create_bill(draft(&f, BillKind::Bill, vec![line(hosting, 30_000_00)])).await?;
    assert_eq!(bill.due_on, date(2027, 5, 5));
    let bill = approved(&f, bill).await;
    assert_eq!(bill.status, BillStatus::Open);
    assert_eq!(bill.number.as_deref(), Some("SW-BILL-0001"));

    let accrual = balances(f.unit, Basis::Accrual).await;
    assert_eq!(balance(&accrual, "5310"), 30_000_00);
    assert_eq!(balance(&accrual, "2100"), 30_000_00);
    assert_eq!(balance(&balances(f.unit, Basis::Cash).await, "5310"), 0);

    purchases::pay(VendorPaymentInput {
        business_unit_id: f.unit,
        location_id: f.location,
        vendor_id: f.vendor.id,
        account_id: f.bank.id,
        paid_on: date(2027, 5, 1),
        amount_cents: 10_000_00,
        method: "bank_transfer".into(),
        reference: None,
        allocations: vec![BillAllocation {
            bill_id: bill.id,
            amount_cents: 10_000_00,
        }],
        created_by_id: None,
    })
    .await?;

    let bill = bill.fresh().await?.unwrap();
    assert_eq!(bill.status, BillStatus::PartiallyPaid);
    assert_eq!(bill.outstanding_cents(), 20_000_00);
    assert_eq!(balance(&balances(f.unit, Basis::Accrual).await, "2100"), 20_000_00);
    let cash = balances(f.unit, Basis::Cash).await;
    assert_eq!(balance(&cash, "5310"), 10_000_00);
    assert_eq!(balance(&cash, "1200"), -10_000_00);

    let credit = purchases::credit_bill(bill.clone(), 5_000_00, date(2027, 5, 10), "Downtime", None).await?;
    assert_eq!(credit.number, "SW-VC-0001");
    let accrual = balances(f.unit, Basis::Accrual).await;
    assert_eq!(balance(&accrual, "2100"), 15_000_00);
    assert_eq!(balance(&accrual, "5310"), 25_000_00);

    Ok(())
}

#[laravel::test]
async fn expenses_need_a_receipt_and_post_on_both_bases(_app: Application) -> laravel::Result<()> {
    let f = fixture().await;
    let bill = purchases::create_bill(draft(
        &f,
        BillKind::Expense,
        vec![line(account("5900").await, 2_500_00)],
    ))
    .await?;

    let error = purchases::submit(&f.clerk, bill.clone()).await.unwrap_err();
    assert!(error.to_string().contains("attached"));

    let mut bill = bill;
    update!(bill {
        attachment_path: Some(String::from("bills/receipt.pdf"))
    })
    .await?;
    let bill = approved(&f, bill).await;

    assert_eq!(bill.status, BillStatus::Paid);
    assert_eq!(bill.number.as_deref(), Some("SW-EXP-0001"));
    for basis in [Basis::Accrual, Basis::Cash] {
        let rows = balances(f.unit, basis).await;
        assert_eq!(balance(&rows, "5900"), 2_500_00);
        assert_eq!(balance(&rows, "1200"), -2_500_00);
    }

    let draft_without_account = BillDraft {
        paid_from_account_id: None,
        ..draft(&f, BillKind::Expense, vec![line(account("5900").await, 1_00)])
    };
    assert!(purchases::create_bill(draft_without_account).await.is_err());

    Ok(())
}

#[laravel::test]
async fn shared_lines_charge_the_other_unit_through_due_to_and_from(_app: Application) -> laravel::Result<()> {
    let f = fixture().await;
    let rent = account("5400").await;
    let lines = purchases::split_line(
        line(rent, 100_000_01),
        &[
            LineSplit {
                business_unit_id: Some(f.unit),
                cost_centre_id: None,
                percent: Some(Decimal::from(60)),
                amount_cents: None,
            },
            LineSplit {
                business_unit_id: Some(f.other_unit),
                cost_centre_id: None,
                percent: Some(Decimal::from(40)),
                amount_cents: None,
            },
        ],
    )?;
    assert_eq!(
        lines.iter().map(|line| line.amount_cents).collect::<Vec<_>>(),
        vec![60_000_01, 40_000_00]
    );

    let bill = purchases::create_bill(draft(&f, BillKind::Bill, lines)).await?;
    approved(&f, bill).await;

    let ours = balances(f.unit, Basis::Accrual).await;
    assert_eq!(balance(&ours, "5400"), 60_000_01);
    assert_eq!(balance(&ours, "1350"), 40_000_00);
    assert_eq!(balance(&ours, "2100"), 100_000_01);

    let theirs = balances(f.other_unit, Basis::Accrual).await;
    assert_eq!(balance(&theirs, "5400"), 40_000_00);
    assert_eq!(balance(&theirs, "2350"), 40_000_00);

    let bad = purchases::split_line(
        line(rent, 100_00),
        &[LineSplit {
            business_unit_id: Some(f.other_unit),
            cost_centre_id: None,
            percent: None,
            amount_cents: Some(90_00),
        }],
    );
    assert!(matches!(bad, Err(PurchaseError::BadSplit)));

    Ok(())
}

#[laravel::test]
async fn usd_bills_book_the_exchange_difference_when_paid(_app: Application) -> laravel::Result<()> {
    let f = fixture().await;
    let rate: Decimal = "300".parse().unwrap();
    let bill = purchases::create_bill(BillDraft {
        currency: "USD".into(),
        exchange_rate: Some(rate),
        ..draft(
            &f,
            BillKind::Bill,
            vec![BillLineInput {
                foreign_amount_cents: Some(100_00),
                ..line(account("5310").await, 30_000_00)
            }],
        )
    })
    .await?;
    assert_eq!(bill.foreign_total_cents, Some(100_00));
    let bill = approved(&f, bill).await;

    purchases::pay(VendorPaymentInput {
        business_unit_id: f.unit,
        location_id: f.location,
        vendor_id: f.vendor.id,
        account_id: f.bank.id,
        paid_on: date(2027, 5, 1),
        amount_cents: 31_000_00,
        method: "card".into(),
        reference: None,
        allocations: vec![BillAllocation {
            bill_id: bill.id,
            amount_cents: 30_000_00,
        }],
        created_by_id: None,
    })
    .await?;

    assert_eq!(bill.fresh().await?.unwrap().status, BillStatus::Paid);
    let accrual = balances(f.unit, Basis::Accrual).await;
    assert_eq!(balance(&accrual, "2100"), 0);
    assert_eq!(balance(&accrual, "5510"), 1_000_00);
    assert_eq!(balance(&accrual, "1200"), -31_000_00);

    Ok(())
}

#[laravel::test]
async fn bills_over_the_limit_wait_for_approval(_app: Application) -> laravel::Result<()> {
    let f = fixture().await;
    let finance_role = Role::first_where(Role::name.eq("Head of Finance")).await?.unwrap();
    let rule = create!(ApprovalRule {
        transaction_type: TransactionType::Expense,
        business_unit_id: f.unit,
        min_amount: Decimal::from(50_000),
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

    let small = purchases::create_bill(draft(&f, BillKind::Bill, vec![line(account("5310").await, 10_000_00)])).await?;
    assert_eq!(approved(&f, small).await.status, BillStatus::Open);

    let big = purchases::create_bill(draft(&f, BillKind::Bill, vec![line(account("5310").await, 80_000_00)])).await?;
    assert_eq!(approved(&f, big.clone()).await.status, BillStatus::PendingApproval);

    let request =
        ApprovalRequest::first_where(ApprovalRequest::subject_type.eq("bill") & ApprovalRequest::subject_id.eq(big.id))
            .await?
            .unwrap();
    approvals::reject(&finance, request.id, "Get a second quote").await?;
    assert_eq!(big.fresh().await?.unwrap().status, BillStatus::Rejected);

    Ok(())
}
