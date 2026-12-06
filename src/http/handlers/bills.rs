use laravel::numeric::Decimal;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::access::{self, UnitAccess};
use crate::actions::purchases::{self, BillDraft, BillLineInput, LineSplit};
use crate::models::{
    Account, Action, Bill, BillKind, BillStatus, BusinessUnit, CostCentre, Location, Module, User, Vendor,
};

#[laravel::query]
#[derive(Default)]
pub struct BillFilters {
    pub business_unit_id: Option<u64>,
    pub vendor_id: Option<u64>,
    pub kind: Option<BillKind>,
    pub status: Option<BillStatus>,
    /// Only bills still to pay: open or partly paid.
    pub open: Option<bool>,
    pub from: Option<Date>,
    pub to: Option<Date>,
}

#[laravel::input]
pub struct SplitFields {
    #[validate(exists(BusinessUnit::id))]
    business_unit_id: Option<u64>,
    #[validate(exists(CostCentre::id))]
    cost_centre_id: Option<u64>,
    percent: Option<Decimal>,
    #[validate(min_value(1))]
    amount_cents: Option<i64>,
}

#[laravel::input]
pub struct BillLineFields {
    #[validate(required, max_length(255))]
    description: String,
    #[validate(required, exists(Account::id))]
    account_id: u64,
    #[validate(exists(BusinessUnit::id))]
    business_unit_id: Option<u64>,
    #[validate(exists(CostCentre::id))]
    cost_centre_id: Option<u64>,
    /// LKR amount; for a foreign-currency bill leave it out and give `foreign_amount_cents`.
    #[validate(min_value(1))]
    amount_cents: Option<i64>,
    #[validate(min_value(1))]
    foreign_amount_cents: Option<i64>,
    #[serde(default)]
    #[validate(max_items(10))]
    splits: Vec<SplitFields>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewBill {
    #[validate(required, exists(BusinessUnit::id))]
    business_unit_id: u64,
    #[validate(required, exists(Location::id))]
    location_id: u64,
    #[validate(required_if(kind, "bill"), exists(Vendor::id))]
    vendor_id: Option<u64>,
    kind: BillKind,
    #[validate(max_length(100))]
    vendor_reference: Option<String>,
    #[validate(required)]
    bill_date: Date,
    #[validate(after_or_equal(bill_date))]
    due_on: Option<Date>,
    #[serde(default = "lkr")]
    #[validate(min_length(3), max_length(3))]
    currency: String,
    exchange_rate: Option<Decimal>,
    #[validate(required_if(kind, "expense"), exists(Account::id))]
    paid_from_account_id: Option<u64>,
    notes: Option<String>,
    #[validate(required, min_items(1), max_items(200))]
    lines: Vec<BillLineFields>,
}

fn lkr() -> String {
    "LKR".into()
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<BillFilters>,
) -> laravel::Result<Json<Paginator<Bill>>> {
    let units = access::units_for(&user, Module::Purchases, Action::View).await?;
    laravel::abort_if(units.is_empty(), 403)?;

    let mut query = Bill::query();
    if let UnitAccess::Only(ids) = units {
        query = query.filter(Bill::business_unit_id.is_in(ids));
    }
    if let Some(unit) = filters.business_unit_id {
        query = query.filter(Bill::business_unit_id.eq(unit));
    }
    if let Some(vendor_id) = filters.vendor_id {
        query = query.filter(Bill::vendor_id.eq(vendor_id));
    }
    if let Some(kind) = filters.kind {
        query = query.filter(Bill::kind.eq(kind));
    }
    if let Some(status) = filters.status {
        query = query.filter(Bill::status.eq(status));
    }
    if filters.open == Some(true) {
        query = query.filter(Bill::status.is_in([BillStatus::Open, BillStatus::PartiallyPaid]));
    }
    if let Some(from) = filters.from {
        query = query.filter(Bill::bill_date.ge(from));
    }
    if let Some(to) = filters.to {
        query = query.filter(Bill::bill_date.le(to));
    }

    Ok(Json(
        query
            .order_by(Bill::bill_date.desc())
            .order_by(Bill::id.desc())
            .paginate(50)
            .await?,
    ))
}

pub async fn show(Authenticated(user): Authenticated<User>, mut bill: Bill) -> laravel::Result<Json<Bill>> {
    access::authorize(&user, Module::Purchases, Action::View, Some(bill.business_unit_id)).await?;

    bill.load((Bill::lines, Bill::vendor)).await?;

    Ok(Json(bill))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewBill>,
) -> laravel::Result<(StatusCode, Json<Bill>)> {
    access::authorize(&user, Module::Purchases, Action::Create, Some(input.business_unit_id)).await?;

    let foreign = input.currency != "LKR";
    let rate = match (&input.exchange_rate, foreign) {
        (Some(rate), true) if *rate > Decimal::from(0) => Some(rate.clone()),
        (_, true) => invalid!(exchange_rate => "A foreign-currency bill needs its exchange rate to LKR."),
        (_, false) => None,
    };

    let mut lines = Vec::new();
    for fields in input.lines {
        let amount_cents = match (&rate, fields.amount_cents, fields.foreign_amount_cents) {
            (Some(rate), None, Some(foreign_cents)) => (Decimal::from(foreign_cents) * rate)
                .with_scale(0)
                .to_i64()
                .unwrap_or_default(),
            (Some(_), Some(amount), Some(_)) => amount,
            (None, Some(amount), None) => amount,
            _ => invalid!(lines => "Give each line an LKR amount, or a foreign amount on a foreign-currency bill."),
        };
        let line = BillLineInput {
            business_unit_id: fields.business_unit_id,
            account_id: fields.account_id,
            cost_centre_id: fields.cost_centre_id,
            description: fields.description,
            amount_cents,
            foreign_amount_cents: fields.foreign_amount_cents,
        };
        let splits: Vec<LineSplit> = fields
            .splits
            .into_iter()
            .map(|split| LineSplit {
                business_unit_id: split.business_unit_id,
                cost_centre_id: split.cost_centre_id,
                percent: split.percent,
                amount_cents: split.amount_cents,
            })
            .collect();
        lines.extend(purchases::split_line(line, &splits)?);
    }

    let mut bill = Box::pin(purchases::create_bill(BillDraft {
        business_unit_id: input.business_unit_id,
        location_id: input.location_id,
        vendor_id: input.vendor_id,
        kind: input.kind,
        vendor_reference: input.vendor_reference,
        bill_date: input.bill_date,
        due_on: input.due_on,
        currency: input.currency,
        exchange_rate: rate,
        paid_from_account_id: input.paid_from_account_id,
        notes: input.notes,
        lines,
        created_by_id: Some(user.id),
    }))
    .await?;

    bill.load(Bill::lines).await?;

    Ok((StatusCode::CREATED, Json(bill)))
}
