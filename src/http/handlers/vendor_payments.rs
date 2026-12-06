use laravel::db;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::access::{self, UnitAccess};
use crate::actions::purchases::{self, BillAllocation, VendorPaymentInput};
use crate::audit::{self, Entry};
use crate::models::{Account, Action, Bill, BusinessUnit, Location, Module, User, Vendor, VendorPayment};

#[laravel::query]
#[derive(Default)]
pub struct PaymentFilters {
    pub business_unit_id: Option<u64>,
    pub vendor_id: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewVendorPayment {
    #[validate(required, exists(BusinessUnit::id))]
    business_unit_id: u64,
    #[validate(required, exists(Location::id))]
    location_id: u64,
    #[validate(required, exists(Vendor::id))]
    vendor_id: u64,
    #[validate(required, exists(Account::id))]
    account_id: u64,
    #[validate(required)]
    paid_on: Date,
    #[validate(required, min_value(1))]
    amount_cents: i64,
    #[validate(required, one_of("cash", "bank_transfer", "card", "cheque", "online"))]
    method: String,
    #[validate(max_length(255))]
    reference: Option<String>,
    #[validate(required, min_items(1), max_items(100))]
    allocations: Vec<AllocationFields>,
}

#[laravel::input]
pub struct AllocationFields {
    #[validate(required, exists(Bill::id))]
    bill_id: u64,
    #[validate(required, min_value(1))]
    amount_cents: i64,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<PaymentFilters>,
) -> laravel::Result<Json<Paginator<VendorPayment>>> {
    let units = access::units_for(&user, Module::Purchases, Action::View).await?;
    laravel::abort_if(units.is_empty(), 403)?;

    let mut query = VendorPayment::query();
    if let UnitAccess::Only(ids) = units {
        query = query.filter(VendorPayment::business_unit_id.is_in(ids));
    }
    if let Some(unit) = filters.business_unit_id {
        query = query.filter(VendorPayment::business_unit_id.eq(unit));
    }
    if let Some(vendor_id) = filters.vendor_id {
        query = query.filter(VendorPayment::vendor_id.eq(vendor_id));
    }

    Ok(Json(
        query
            .order_by(VendorPayment::paid_on.desc())
            .order_by(VendorPayment::id.desc())
            .paginate(50)
            .await?,
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewVendorPayment>,
) -> laravel::Result<(StatusCode, Json<VendorPayment>)> {
    access::authorize(&user, Module::Purchases, Action::Create, Some(input.business_unit_id)).await?;

    let payment = db::transaction(async |_| {
        let payment = Box::pin(purchases::pay(VendorPaymentInput {
            business_unit_id: input.business_unit_id,
            location_id: input.location_id,
            vendor_id: input.vendor_id,
            account_id: input.account_id,
            paid_on: input.paid_on,
            amount_cents: input.amount_cents,
            method: input.method.clone(),
            reference: input.reference.clone(),
            allocations: input
                .allocations
                .iter()
                .map(|allocation| BillAllocation {
                    bill_id: allocation.bill_id,
                    amount_cents: allocation.amount_cents,
                })
                .collect(),
            created_by_id: Some(user.id),
        }))
        .await?;

        audit::record(
            Some(&user),
            Entry::new("vendor_payment.made", "vendor_payment", payment.id)
                .unit(payment.business_unit_id)
                .after(&payment),
        )
        .await?;

        Ok(payment)
    })
    .await?;

    Ok((StatusCode::CREATED, Json(payment)))
}
