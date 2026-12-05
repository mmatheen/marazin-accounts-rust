use std::collections::BTreeMap;

use laravel::db::Json;
use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    Payhere,
    Cash,
    BankTransfer,
    Card,
    Cheque,
    InstalmentProvider,
    StudentCredit,
}

impl PaymentMethod {
    pub fn needs_bank_account(self) -> bool {
        matches!(
            self,
            Self::BankTransfer | Self::Card | Self::Cheque | Self::InstalmentProvider
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CustodyStatus {
    WithAdmin,
    HandedOver,
    Deposited,
}

#[model(table = "academy_payments")]
pub struct Payment {
    pub id: u64,
    pub number: String,
    pub student_id: u64,
    pub enrolment_id: u64,
    pub received_on: Date,
    pub amount_cents: i64,
    #[default]
    pub pass_through_cents: i64,
    #[default]
    pub credit_cents: i64,
    pub method: PaymentMethod,
    pub reference: Option<String>,
    pub bank_account_id: Option<u64>,
    pub payhere_payment_id: Option<String>,
    pub custody_status: Option<CustodyStatus>,
    pub cash_handover_id: Option<u64>,
    pub recorded_by: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Payment {
    /// Fee revenue the payment brought in, the base for mentor shares and commission.
    pub fn revenue_cents(&self) -> i64 {
        self.amount_cents - self.pass_through_cents - self.credit_cents
    }
}

#[model(table = "academy_payment_allocations")]
pub struct PaymentAllocation {
    pub id: u64,
    pub payment_id: u64,
    pub installment_id: u64,
    pub amount_cents: i64,
    pub pass_through_cents: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "academy_cash_handovers")]
pub struct CashHandover {
    pub id: u64,
    pub handed_over_by: u64,
    pub received_by: u64,
    pub amount_cents: i64,
    pub denominations: Json<BTreeMap<String, i64>>,
    pub acknowledged_at: Option<Timestamp>,
    pub bank_account_id: Option<u64>,
    pub deposited_on: Option<Date>,
    pub deposit_reference: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
