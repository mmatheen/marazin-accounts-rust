//! Receivables and payables aging: open invoices and bills grouped by client or vendor and by how many days
//! past due they are on the report date. Amounts are what is still outstanding today; documents dated after
//! the report date are left out.

use std::collections::BTreeMap;

use laravel::time::civil::Date;
use serde::Serialize;

use crate::access::UnitAccess;
use crate::models::{Bill, BillKind, BillStatus, Client, Invoice, InvoiceStatus, Vendor};

#[derive(Debug, Default, Clone, Serialize, PartialEq, Eq)]
pub struct Buckets {
    pub current_cents: i64,
    pub days_1_30_cents: i64,
    pub days_31_60_cents: i64,
    pub days_61_90_cents: i64,
    pub over_90_cents: i64,
    pub total_cents: i64,
}

impl Buckets {
    fn add(&mut self, days_overdue: i64, amount_cents: i64) {
        let bucket = match days_overdue {
            ..=0 => &mut self.current_cents,
            1..=30 => &mut self.days_1_30_cents,
            31..=60 => &mut self.days_31_60_cents,
            61..=90 => &mut self.days_61_90_cents,
            _ => &mut self.over_90_cents,
        };
        *bucket += amount_cents;
        self.total_cents += amount_cents;
    }
}

#[derive(Debug, Serialize)]
pub struct AgingRow {
    pub party_id: u64,
    pub name: String,
    pub documents: usize,
    #[serde(flatten)]
    pub buckets: Buckets,
}

#[derive(Debug, Serialize)]
pub struct Aging {
    pub as_of: Date,
    pub rows: Vec<AgingRow>,
    pub totals: Buckets,
}

struct Open {
    party_id: u64,
    due_on: Date,
    outstanding_cents: i64,
}

fn days_overdue(as_of: Date, due_on: Date) -> laravel::Result<i64> {
    Ok(i64::from(as_of.since(due_on)?.get_days()))
}

fn build(as_of: Date, open: Vec<Open>, names: BTreeMap<u64, String>) -> laravel::Result<Aging> {
    let mut rows: BTreeMap<u64, AgingRow> = BTreeMap::new();
    let mut totals = Buckets::default();

    for document in open.into_iter().filter(|document| document.outstanding_cents != 0) {
        let days = days_overdue(as_of, document.due_on)?;
        let row = rows.entry(document.party_id).or_insert_with(|| AgingRow {
            party_id: document.party_id,
            name: names.get(&document.party_id).cloned().unwrap_or_default(),
            documents: 0,
            buckets: Buckets::default(),
        });
        row.documents += 1;
        row.buckets.add(days, document.outstanding_cents);
        totals.add(days, document.outstanding_cents);
    }

    let mut rows: Vec<AgingRow> = rows.into_values().collect();
    rows.sort_by(|a, b| {
        b.buckets
            .total_cents
            .cmp(&a.buckets.total_cents)
            .then(a.name.cmp(&b.name))
    });

    Ok(Aging { as_of, rows, totals })
}

pub async fn receivables(units: UnitAccess, business_unit_id: Option<u64>, as_of: Date) -> laravel::Result<Aging> {
    let mut query = Invoice::query()
        .filter(Invoice::status.is_in([InvoiceStatus::Issued, InvoiceStatus::PartiallyPaid]))
        .filter(Invoice::issued_on.le(as_of));
    if let UnitAccess::Only(ids) = units {
        query = query.filter(Invoice::business_unit_id.is_in(ids));
    }
    if let Some(unit) = business_unit_id {
        query = query.filter(Invoice::business_unit_id.eq(unit));
    }

    let open: Vec<Open> = query
        .get()
        .await?
        .iter()
        .map(|invoice| Open {
            party_id: invoice.client_id,
            due_on: invoice.due_on,
            outstanding_cents: invoice.outstanding_cents(),
        })
        .collect();
    let ids: Vec<u64> = open.iter().map(|document| document.party_id).collect();
    let names = Client::query()
        .filter(Client::id.is_in(ids))
        .get()
        .await?
        .into_iter()
        .map(|client| (client.id, client.name))
        .collect();

    build(as_of, open, names)
}

pub async fn payables(units: UnitAccess, business_unit_id: Option<u64>, as_of: Date) -> laravel::Result<Aging> {
    let mut query = Bill::query()
        .filter(Bill::kind.eq(BillKind::Bill))
        .filter(Bill::status.is_in([BillStatus::Open, BillStatus::PartiallyPaid]))
        .filter(Bill::bill_date.le(as_of));
    if let UnitAccess::Only(ids) = units {
        query = query.filter(Bill::business_unit_id.is_in(ids));
    }
    if let Some(unit) = business_unit_id {
        query = query.filter(Bill::business_unit_id.eq(unit));
    }

    let open: Vec<Open> = query
        .get()
        .await?
        .iter()
        .filter_map(|bill| {
            Some(Open {
                party_id: bill.vendor_id?,
                due_on: bill.due_on,
                outstanding_cents: bill.outstanding_cents(),
            })
        })
        .collect();
    let ids: Vec<u64> = open.iter().map(|document| document.party_id).collect();
    let names = Vendor::query()
        .filter(Vendor::id.is_in(ids))
        .get()
        .await?
        .into_iter()
        .map(|vendor| (vendor.id, vendor.name))
        .collect();

    build(as_of, open, names)
}
