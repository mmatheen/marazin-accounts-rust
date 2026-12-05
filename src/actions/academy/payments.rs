use laravel::db;
use laravel::model::{create, update};
use laravel::sms;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use super::enrolments::Billing;
use super::installments::post_due;
use super::ledger::{
    self, Account, CASH_ON_HAND, COURSE_REVENUE, Journal, PASS_THROUGH, PAYHERE_CLEARING, RECEIVABLES, STUDENT_CREDIT,
};
use super::numbering::{self, RECEIPT};
use crate::audit::{self, Entry};
use crate::models::Basis;
use crate::models::User;
use crate::models::academy::{
    CustodyStatus, Installment, InstallmentStatus, Payment, PaymentAllocation, PaymentMethod, Student, StudentCredit,
};

pub struct NewPayment {
    pub enrolment_id: u64,
    pub received_on: Date,
    pub amount_cents: i64,
    pub method: PaymentMethod,
    pub reference: Option<String>,
    pub bank_account_id: Option<u64>,
    pub payhere_payment_id: Option<String>,
}

/// Records money received for an enrolment and issues the receipt. It settles the oldest
/// instalments first (posting any not yet due), and anything paid beyond the invoice becomes
/// student credit (spec 5.3).
pub async fn record(user: Option<&User>, new: NewPayment) -> laravel::Result<Payment> {
    if new.amount_cents <= 0 {
        invalid!(amount_cents => "The amount must be more than zero.");
    }

    if new.method.needs_bank_account() && new.bank_account_id.is_none() {
        invalid!(bank_account_id => "Choose the bank account the money went into.");
    }

    if let Some(payhere_id) = &new.payhere_payment_id
        && let Some(existing) = Payment::first_where(Payment::payhere_payment_id.eq(payhere_id)).await?
    {
        return Ok(existing);
    }

    let unit = super::unit().await?;

    db::transaction(async |_| {
        let mut billing = Billing::load(new.enrolment_id).await?;
        let student = Student::find_or_fail(billing.enrolment.student_id).await?;

        if new.method == PaymentMethod::StudentCredit && student.credit_balance().await? < new.amount_cents {
            invalid!(amount_cents => "The student doesn't have that much credit.");
        }

        let mut remaining = new.amount_cents;
        let mut allocations = Vec::new();

        for mut installment in billing.open_installments().await? {
            if remaining == 0 {
                break;
            }

            if installment.open_cents() == 0 {
                continue;
            }

            post_due(&mut billing.invoice, &billing.batch, &mut installment, new.received_on).await?;

            let taken = installment.open_cents().min(remaining);
            let pass_through_paid_before = installment.paid_cents.min(installment.pass_through_cents);
            let pass_through = taken
                .min(installment.pass_through_cents - pass_through_paid_before)
                .max(0);
            let paid = installment.paid_cents + taken;

            update!(installment {
                paid_cents: paid,
                status: if paid == installment.amount_cents {
                    InstallmentStatus::Paid
                } else {
                    InstallmentStatus::Due
                },
            })
            .await?;

            allocations.push((installment.id, taken, pass_through));
            remaining -= taken;
        }

        let credit = remaining;

        if new.method == PaymentMethod::StudentCredit && credit > 0 {
            invalid!(amount_cents => "Credit can only settle what the student owes on this enrolment.");
        }

        let allocated: i64 = allocations.iter().map(|(_, amount, _)| amount).sum();
        let pass_through: i64 = allocations.iter().map(|(_, _, pass)| pass).sum();

        let payment = create!(Payment {
            number: numbering::next(RECEIPT).await?,
            student_id: student.id,
            enrolment_id: billing.enrolment.id,
            received_on: new.received_on,
            amount_cents: new.amount_cents,
            pass_through_cents: pass_through,
            credit_cents: credit,
            method: new.method,
            reference: new.reference.clone(),
            bank_account_id: new.bank_account_id,
            payhere_payment_id: new.payhere_payment_id.clone(),
            custody_status: (new.method == PaymentMethod::Cash).then_some(CustodyStatus::WithAdmin),
            recorded_by: user.map(|user| user.id),
        })
        .await?;

        for (installment_id, amount, pass) in &allocations {
            create!(PaymentAllocation {
                payment_id: payment.id,
                installment_id: *installment_id,
                amount_cents: *amount,
                pass_through_cents: *pass,
            })
            .await?;
        }

        if credit > 0 {
            create!(StudentCredit {
                student_id: student.id,
                amount_cents: credit,
                source_type: "academy_payment",
                source_id: payment.id,
                memo: format!("Overpayment on {}", payment.number),
            })
            .await?;
        }

        if new.method == PaymentMethod::StudentCredit {
            create!(StudentCredit {
                student_id: student.id,
                amount_cents: -new.amount_cents,
                source_type: "academy_payment",
                source_id: payment.id,
                memo: format!("Applied to {}", billing.invoice.number),
            })
            .await?;
        }

        let asset = asset_for(&payment);
        let memo = format!("{} for {}", payment.number, billing.invoice.number);

        ledger::post(
            Journal::for_batch(
                Basis::Accrual,
                "academy_payment",
                payment.id,
                payment.received_on,
                &billing.batch,
                &memo,
            )
            .debit(asset, payment.amount_cents)
            .credit(RECEIVABLES, allocated)
            .credit(STUDENT_CREDIT, credit),
        )
        .await?;

        ledger::post(
            Journal::for_batch(
                Basis::Cash,
                "academy_payment",
                payment.id,
                payment.received_on,
                &billing.batch,
                &memo,
            )
            .debit(asset, payment.amount_cents)
            .credit(PASS_THROUGH, pass_through)
            .credit(COURSE_REVENUE, allocated - pass_through)
            .credit(STUDENT_CREDIT, credit),
        )
        .await?;

        audit::record(
            user,
            Entry::new("academy.payment.recorded", "academy_payment", payment.id)
                .unit(unit.id)
                .after(&payment),
        )
        .await?;

        Ok(payment)
    })
    .await
}

/// Where the money sits once received: the admin's cash box, PayHere's settlement, a bank
/// account, or the student's own credit.
pub fn asset_for(payment: &Payment) -> Account {
    match (payment.method, payment.bank_account_id) {
        (PaymentMethod::Cash, _) => Account::Key(CASH_ON_HAND),
        (PaymentMethod::Payhere, _) => Account::Key(PAYHERE_CLEARING),
        (PaymentMethod::StudentCredit, _) => Account::Key(STUDENT_CREDIT),
        (_, Some(bank)) => Account::Bank(bank),
        (_, None) => Account::Key(CASH_ON_HAND),
    }
}

/// What the student still owes on an enrolment, counting instalments not yet due.
pub async fn balance_cents(billing: &Billing) -> laravel::Result<i64> {
    Ok(billing
        .installments()
        .await?
        .iter()
        .filter(|installment| {
            matches!(
                installment.status,
                InstallmentStatus::Scheduled | InstallmentStatus::Due
            )
        })
        .map(Installment::open_cents)
        .sum())
}

/// Texts the student their receipt (spec 5.3). The link to an online receipt comes with the
/// student-facing receipt page, which doesn't exist yet.
pub async fn send_receipt(payment: &Payment) -> laravel::Result<()> {
    let student = Student::find_or_fail(payment.student_id).await?;

    let Some(phone) = &student.phone else {
        return Ok(());
    };

    let billing = Billing::load(payment.enrolment_id).await?;
    let balance = balance_cents(&billing).await?;

    sms::to(phone.as_str())
        .send(format!(
            "Marazin Academy: we received {} (receipt {}) for invoice {}. Balance: {}. Thank you.",
            super::lkr(payment.amount_cents),
            payment.number,
            billing.invoice.number,
            super::lkr(balance),
        ))
        .await?;

    Ok(())
}
