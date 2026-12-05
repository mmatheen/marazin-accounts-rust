use laravel::db;
use laravel::model::{create, update};
use laravel::time::civil::Date;

use super::PurchaseError;
use crate::actions::ledger::{self, Line, Posting};
use crate::actions::numbering;
use crate::models::{Basis, Bill, VendorCredit, VendorPayment, VendorPaymentAllocation};

#[derive(Clone, Debug)]
pub struct BillAllocation {
    pub bill_id: u64,
    pub amount_cents: i64,
}

#[derive(Clone, Debug)]
pub struct VendorPaymentInput {
    pub business_unit_id: u64,
    pub location_id: u64,
    pub vendor_id: u64,
    pub account_id: u64,
    pub paid_on: Date,
    pub amount_cents: i64,
    pub method: String,
    pub reference: Option<String>,
    pub allocations: Vec<BillAllocation>,
    pub created_by_id: Option<u64>,
}

/// Pays vendor bills. `amount_cents` is what actually left the bank or card in LKR; allocations
/// are in the bills' LKR terms, and any difference on foreign-currency bills is an exchange gain or loss.
pub async fn pay(input: VendorPaymentInput) -> laravel::Result<VendorPayment> {
    let allocated: i64 = input.allocations.iter().map(|allocation| allocation.amount_cents).sum();
    if input.allocations.is_empty() || input.amount_cents <= 0 {
        return Err(PurchaseError::PaymentMismatch.into());
    }

    db::transaction(async |_| {
        let mut bills = Vec::with_capacity(input.allocations.len());
        for allocation in &input.allocations {
            let bill = Bill::find_or_fail(allocation.bill_id).await?;
            if bill.vendor_id != Some(input.vendor_id) || bill.business_unit_id != input.business_unit_id {
                return Err(PurchaseError::ForeignBill(bill.id).into());
            }
            if !bill.is_open() {
                return Err(PurchaseError::BillNotOpen(bill.id).into());
            }
            if allocation.amount_cents > bill.outstanding_cents() {
                return Err(PurchaseError::TooMuch(allocation.amount_cents).into());
            }
            bills.push(bill);
        }

        let difference = input.amount_cents - allocated;
        if difference != 0 && !bills.iter().any(Bill::is_foreign) {
            return Err(PurchaseError::PaymentMismatch.into());
        }

        let number = numbering::next(input.business_unit_id, "PAY").await?;
        let payment = create!(VendorPayment {
            business_unit_id: input.business_unit_id,
            location_id: input.location_id,
            vendor_id: input.vendor_id,
            account_id: input.account_id,
            number: &number,
            paid_on: input.paid_on,
            amount_cents: input.amount_cents,
            method: &input.method,
            reference: input.reference.clone(),
            created_by_id: input.created_by_id,
        })
        .await?;

        let payables = ledger::account_for("purchases.payables", input.business_unit_id).await?;
        let memo = format!("Payment {number}");
        let base = || {
            let posting = Posting::new(
                input.business_unit_id,
                input.location_id,
                input.paid_on,
                "vendor_payment",
                &memo,
            )
            .source_id(payment.id)
            .line(Line::credit(input.account_id, input.amount_cents));
            match difference {
                d if d > 0 => posting.line(Line::debit("ledger.exchange_loss", d)),
                d if d < 0 => posting.line(Line::credit("ledger.exchange_gain", -d)),
                _ => posting,
            }
        };
        let mut accrual = base().basis(Basis::Accrual);
        let mut cash = base().basis(Basis::Cash);

        for (allocation, mut bill) in input.allocations.iter().zip(bills) {
            create!(VendorPaymentAllocation {
                vendor_payment_id: payment.id,
                bill_id: bill.id,
                amount_cents: allocation.amount_cents,
            })
            .await?;

            accrual = accrual.line(
                Line::debit(payables, allocation.amount_cents).description(bill.number.clone().unwrap_or_default()),
            );
            cash = cash.lines(ledger::proportional_lines(bill_entry(&bill)?, payables, allocation.amount_cents).await?);

            let paid_cents = bill.paid_cents + allocation.amount_cents;
            let status = Bill {
                paid_cents,
                ..bill.clone()
            }
            .settled_status();
            update!(bill { paid_cents, status }).await?;
        }

        ledger::post(accrual).await?;
        ledger::post(cash).await?;

        Ok(payment)
    })
    .await
}

/// Records a vendor credit that reduces what is owed on a bill and reverses that share of its expense.
pub async fn credit_bill(
    mut bill: Bill,
    amount_cents: i64,
    issued_on: Date,
    reason: &str,
    created_by_id: Option<u64>,
) -> laravel::Result<VendorCredit> {
    if !bill.is_open() {
        return Err(PurchaseError::BillNotOpen(bill.id).into());
    }
    if amount_cents <= 0 || amount_cents > bill.outstanding_cents() {
        return Err(PurchaseError::TooMuch(amount_cents).into());
    }

    db::transaction(async |_| {
        let number = numbering::next(bill.business_unit_id, "VC").await?;
        let credit = create!(VendorCredit {
            bill_id: bill.id,
            number: &number,
            issued_on,
            amount_cents,
            reason,
            created_by_id,
        })
        .await?;

        let payables = ledger::account_for("purchases.payables", bill.business_unit_id).await?;
        let reversed: Vec<Line> = ledger::proportional_lines(bill_entry(&bill)?, payables, amount_cents)
            .await?
            .iter()
            .map(Line::reversed)
            .collect();

        ledger::post(
            Posting::new(
                bill.business_unit_id,
                bill.location_id,
                issued_on,
                "vendor_credit",
                format!("Vendor credit {number}"),
            )
            .source_id(credit.id)
            .basis(Basis::Accrual)
            .line(Line::debit(payables, amount_cents))
            .lines(reversed),
        )
        .await?;

        let credited_cents = bill.credited_cents + amount_cents;
        let status = Bill {
            credited_cents,
            ..bill.clone()
        }
        .settled_status();
        update!(bill { credited_cents, status }).await?;

        Ok(credit)
    })
    .await
}

fn bill_entry(bill: &Bill) -> laravel::Result<u64> {
    bill.journal_entry_id
        .ok_or_else(|| PurchaseError::BillNotOpen(bill.id).into())
}
