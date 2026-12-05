// Amounts are written as rupees_cents, e.g. 120_000_00...
#![allow(clippy::inconsistent_digit_grouping)]

use app::actions::banking::{self, BankingError, NewMoneyAccount, NewTransfer, NewVoucher, ParsedLine, PettyCount};
use app::actions::ledger::{self, AccountBalance, BalanceFilter, Line, Posting};
use app::approvals;
use app::models::{
    Account, AccountType, ApprovalRequest, ApprovalRule, ApprovalRuleLevel, BankRule, BankStatementLine, Basis,
    BusinessUnit, FundTransfer, Location, MoneyAccount, MoneyAccountKind, Role, RoleAssignment, RuleDirection,
    StatementLineStatus, TransactionType, TransferStatus, User,
};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};

struct Fixture {
    unit: u64,
    other_unit: u64,
    location: u64,
    clerk: User,
}

async fn fixture() -> Fixture {
    Fixture {
        unit: BusinessUnit::first_where(BusinessUnit::code.eq("SW"))
            .await
            .unwrap()
            .unwrap()
            .id,
        other_unit: BusinessUnit::first_where(BusinessUnit::code.eq("MA"))
            .await
            .unwrap()
            .unwrap()
            .id,
        location: Location::first_where(Location::name.eq("Online"))
            .await
            .unwrap()
            .unwrap()
            .id,
        clerk: User::factory().create().await.unwrap(),
    }
}

async fn open(unit: u64, kind: MoneyAccountKind, name: &str, float_cents: i64) -> MoneyAccount {
    banking::open_account(NewMoneyAccount {
        business_unit_id: unit,
        kind,
        name: name.into(),
        bank_name: None,
        account_number: None,
        currency: "LKR".into(),
        float_cents,
        custodian_id: None,
    })
    .await
    .unwrap()
}

async fn fund(f: &Fixture, money: &MoneyAccount, cents: i64, on: Date) {
    ledger::post(
        Posting::new(money.business_unit_id, f.location, on, "test_opening", "Opening")
            .line(Line::debit(money.account_id, cents))
            .line(Line::credit("ledger.opening_balance_equity", cents)),
    )
    .await
    .unwrap();
}

fn transfer(f: &Fixture, from: &MoneyAccount, to: &MoneyAccount, cents: i64) -> NewTransfer {
    NewTransfer {
        from_money_account_id: from.id,
        to_money_account_id: to.id,
        location_id: f.location,
        transferred_on: date(2027, 4, 10),
        amount_cents: cents,
        reference: None,
        memo: None,
    }
}

async fn balances(unit: u64) -> Vec<AccountBalance> {
    ledger::trial_balance(&BalanceFilter::as_of(date(2027, 6, 30)).unit(unit).basis(Basis::Accrual))
        .await
        .unwrap()
}

fn balance(rows: &[AccountBalance], code: &str) -> i64 {
    rows.iter()
        .find(|row| row.code == code)
        .map_or(0, AccountBalance::balance_cents)
}

fn rows(lines: &[&[&str]]) -> Vec<Vec<String>> {
    lines
        .iter()
        .map(|row| row.iter().map(|cell| cell.to_string()).collect())
        .collect()
}

#[laravel::test]
async fn money_accounts_get_their_own_ledger_accounts(_app: Application) -> laravel::Result<()> {
    let f = fixture().await;
    let first = open(f.unit, MoneyAccountKind::Bank, "Commercial Bank current", 0).await;
    let second = open(f.other_unit, MoneyAccountKind::Bank, "HNB current", 0).await;
    let petty = open(f.unit, MoneyAccountKind::PettyCash, "Office petty cash", 20_000_00).await;
    let card = open(f.unit, MoneyAccountKind::Card, "Company card", 0).await;

    let account = Account::find_or_fail(first.account_id).await?;
    assert_eq!(account.code, "1201");
    assert_eq!(account.name, "SW Commercial Bank current");
    assert_eq!(account.business_unit_id, Some(f.unit));
    assert_eq!(Account::find_or_fail(second.account_id).await?.code, "1202");
    assert_eq!(Account::find_or_fail(petty.account_id).await?.code, "1121");
    let card_account = Account::find_or_fail(card.account_id).await?;
    assert_eq!(
        (card_account.code.as_str(), card_account.account_type),
        ("2111", AccountType::Liability)
    );

    Ok(())
}

#[laravel::test]
async fn transfers_post_within_and_between_units(_app: Application) -> laravel::Result<()> {
    let f = fixture().await;
    let main = open(f.unit, MoneyAccountKind::Bank, "Main", 0).await;
    let savings = open(f.unit, MoneyAccountKind::Bank, "Savings", 0).await;
    let academy = open(f.other_unit, MoneyAccountKind::Bank, "Academy", 0).await;
    fund(&f, &main, 500_000_00, date(2027, 4, 1)).await;

    let (moved, _) = banking::request_transfer(&f.clerk, transfer(&f, &main, &savings, 100_000_00)).await?;
    assert_eq!(moved.fresh().await?.unwrap().status, TransferStatus::Completed);
    assert_eq!(banking::book_balance(&savings, date(2027, 4, 30)).await?, 100_000_00);

    banking::request_transfer(&f.clerk, transfer(&f, &main, &academy, 50_000_00)).await?;
    assert_eq!(banking::book_balance(&main, date(2027, 4, 30)).await?, 350_000_00);
    assert_eq!(banking::book_balance(&academy, date(2027, 4, 30)).await?, 50_000_00);
    assert_eq!(balance(&balances(f.unit).await, "1350"), 50_000_00);
    assert_eq!(balance(&balances(f.other_unit).await, "2350"), 50_000_00);

    let same = banking::request_transfer(&f.clerk, transfer(&f, &main, &main, 1_00)).await;
    assert!(same.is_err());

    Ok(())
}

#[laravel::test]
async fn transfers_over_the_limit_wait_for_approval(_app: Application) -> laravel::Result<()> {
    let f = fixture().await;
    let finance_role = Role::first_where(Role::name.eq("Head of Finance")).await?.unwrap();
    let rule = create!(ApprovalRule {
        transaction_type: TransactionType::FundTransfer,
        business_unit_id: f.unit,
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
    let main = open(f.unit, MoneyAccountKind::Bank, "Main", 0).await;
    let academy = open(f.other_unit, MoneyAccountKind::Bank, "Academy", 0).await;

    let (pending, request) = banking::request_transfer(&f.clerk, transfer(&f, &main, &academy, 9_000_00)).await?;
    assert_eq!(pending.status, TransferStatus::PendingApproval);
    assert_eq!(banking::book_balance(&academy, date(2027, 4, 30)).await?, 0);

    approvals::approve(&finance, request.id).await?;
    assert_eq!(pending.fresh().await?.unwrap().status, TransferStatus::Completed);
    assert_eq!(banking::book_balance(&academy, date(2027, 4, 30)).await?, 9_000_00);

    let (refused, _) = banking::request_transfer(&f.clerk, transfer(&f, &main, &academy, 1_000_00)).await?;
    let request = ApprovalRequest::first_where(
        ApprovalRequest::subject_type.eq("fund_transfer") & ApprovalRequest::subject_id.eq(refused.id),
    )
    .await?
    .unwrap();
    approvals::reject(&finance, request.id, "Not this month").await?;
    assert_eq!(
        FundTransfer::find_or_fail(refused.id).await?.status,
        TransferStatus::Rejected
    );

    Ok(())
}

#[laravel::test]
async fn petty_cash_is_spent_topped_up_and_counted(_app: Application) -> laravel::Result<()> {
    let f = fixture().await;
    let bank = open(f.unit, MoneyAccountKind::Bank, "Main", 0).await;
    let petty = open(f.unit, MoneyAccountKind::PettyCash, "Office box", 10_000_00).await;
    fund(&f, &bank, 100_000_00, date(2027, 4, 1)).await;

    banking::request_top_up(&f.clerk, &petty, bank.id, f.location, date(2027, 4, 2)).await?;
    assert_eq!(banking::book_balance(&petty, date(2027, 4, 2)).await?, 10_000_00);

    let voucher = |cents: i64| NewVoucher {
        location_id: f.location,
        spent_on: date(2027, 4, 3),
        account_id: 0,
        cost_centre_id: None,
        description: "Tea and sugar".into(),
        paid_to: Some("Keells".into()),
        amount_cents: cents,
        attachment_path: None,
        created_by_id: None,
    };
    let general = Account::by_code("5900").await?.id;
    let recorded = banking::record_voucher(
        &petty,
        NewVoucher {
            account_id: general,
            ..voucher(2_500_00)
        },
    )
    .await?;
    assert_eq!(recorded.number, "SW-PCV-0001");
    let too_much = banking::record_voucher(
        &petty,
        NewVoucher {
            account_id: general,
            ..voucher(9_000_00)
        },
    )
    .await;
    assert!(too_much.unwrap_err().to_string().contains("holds only"));

    let count = banking::count_petty_cash(
        &petty,
        PettyCount {
            location_id: f.location,
            counted_on: date(2027, 4, 4),
            counted_cents: 7_400_00,
            notes: None,
            counted_by_id: None,
        },
    )
    .await?;
    assert_eq!((count.book_cents, count.difference_cents), (7_500_00, -100_00));
    assert_eq!(banking::book_balance(&petty, date(2027, 4, 4)).await?, 7_400_00);
    assert_eq!(balance(&balances(f.unit).await, "5520"), 100_00);

    let (top_up, _) = banking::request_top_up(&f.clerk, &petty, bank.id, f.location, date(2027, 4, 5)).await?;
    assert_eq!(top_up.amount_cents, 2_600_00);
    let full = banking::request_top_up(&f.clerk, &petty, bank.id, f.location, date(2027, 4, 5)).await;
    assert_eq!(full.unwrap_err().to_string(), BankingError::NoTopUpNeeded.to_string());

    Ok(())
}

#[laravel::test]
async fn statements_are_read_from_common_bank_layouts(_app: Application) -> laravel::Result<()> {
    let debit_credit = rows(&[
        &["Commercial Bank of Ceylon PLC"],
        &["Account statement", "", "", ""],
        &["Txn Date", "Description", "Cheque No", "Debit", "Credit", "Balance"],
        &["01/04/2027", "SERVICE CHARGE", "", "250.00", "", "99,750.00"],
        &["02/04/2027", "CEFT CLIENT X", "", "", "1,20,000.00", "219,750.00"],
        &["", "", "", "", "", ""],
    ]);
    let lines = banking::parse_rows(&debit_credit)?;
    assert_eq!(
        lines,
        vec![
            ParsedLine {
                posted_on: date(2027, 4, 1),
                description: "SERVICE CHARGE".into(),
                reference: None,
                amount_cents: -250_00,
            },
            ParsedLine {
                posted_on: date(2027, 4, 2),
                description: "CEFT CLIENT X".into(),
                reference: None,
                amount_cents: 120_000_00,
            },
        ]
    );

    let signed = rows(&[
        &["Date", "Narration", "Amount"],
        &["2027-04-03", "Card purchase", "(1,500.00)"],
        &["2027-04-04", "Interest", "12.34"],
    ]);
    let amounts: Vec<i64> = banking::parse_rows(&signed)?
        .iter()
        .map(|line| line.amount_cents)
        .collect();
    assert_eq!(amounts, vec![-1_500_00, 12_34]);

    let csv = "Date,Description,Amount\n05/04/2027,\"Fee, monthly\",-100\n"
        .as_bytes()
        .to_vec();
    let parsed = banking::parse_rows(&banking::read_rows("april.csv", csv)?)?;
    assert_eq!(parsed[0].description, "Fee, monthly");

    assert!(banking::parse_rows(&rows(&[&["Foo", "Bar"]])).is_err());
    assert!(banking::read_rows("april.pdf", vec![]).is_err());

    Ok(())
}

#[laravel::test]
async fn imports_match_entries_apply_rules_and_reconcile(_app: Application) -> laravel::Result<()> {
    let f = fixture().await;
    let bank = open(f.unit, MoneyAccountKind::Bank, "Main", 0).await;
    let savings = open(f.unit, MoneyAccountKind::Bank, "Savings", 0).await;
    fund(&f, &bank, 100_000_00, date(2027, 3, 31)).await;
    banking::request_transfer(&f.clerk, transfer(&f, &bank, &savings, 40_000_00)).await?;
    // A cheque written on 12 April that the bank has not cleared yet.
    banking::request_transfer(
        &f.clerk,
        NewTransfer {
            transferred_on: date(2027, 4, 12),
            ..transfer(&f, &bank, &savings, 5_000_00)
        },
    )
    .await?;
    create!(BankRule {
        contains: "service charge",
        direction: RuleDirection::MoneyOut,
        account_id: Account::by_code("5500").await?.id,
        description: Some("Bank charges".to_string()),
    })
    .await?;

    let statement = vec![
        ParsedLine {
            posted_on: date(2027, 3, 31),
            description: "Opening deposit".into(),
            reference: None,
            amount_cents: 100_000_00,
        },
        ParsedLine {
            posted_on: date(2027, 4, 11),
            description: "Own account transfer".into(),
            reference: None,
            amount_cents: -40_000_00,
        },
        ParsedLine {
            posted_on: date(2027, 4, 15),
            description: "SERVICE CHARGE APR".into(),
            reference: None,
            amount_cents: -300_00,
        },
        ParsedLine {
            posted_on: date(2027, 4, 20),
            description: "Unknown deposit".into(),
            reference: None,
            amount_cents: 1_000_00,
        },
    ];
    let import = banking::import_statement(&bank, "april.csv", statement.clone(), None).await?;
    assert_eq!((import.line_count, import.matched_count), (4, 3));
    let again = banking::import_statement(&bank, "april.csv", statement, None).await?;
    assert_eq!(again.line_count, 0);
    assert_eq!(balance(&balances(f.unit).await, "5500"), 300_00);

    let error = banking::reconcile(&bank, date(2027, 4, 30), 60_700_00, None)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("1 statement lines"));

    let unknown = BankStatementLine::first_where(BankStatementLine::status.eq(StatementLineStatus::Unmatched))
        .await?
        .unwrap();
    banking::categorise(
        &bank,
        unknown,
        Account::by_code("4900").await?.id,
        None,
        "Interest",
        None,
    )
    .await?;

    let summary = banking::summarise(&bank, date(2027, 4, 30), 60_700_00).await?;
    assert_eq!(summary.book_balance_cents, 55_700_00);
    assert_eq!(summary.uncleared_cents, -5_000_00);
    assert!(summary.agrees());

    let error = banking::reconcile(&bank, date(2027, 4, 30), 61_000_00, None)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("do not agree"));
    let (reconciliation, _) = banking::reconcile(&bank, date(2027, 4, 30), 60_700_00, None).await?;
    let reconciled = BankStatementLine::query()
        .filter(BankStatementLine::bank_reconciliation_id.eq(reconciliation.id))
        .count()
        .await?;
    assert_eq!(reconciled, 4);

    Ok(())
}
