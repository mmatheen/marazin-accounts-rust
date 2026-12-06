use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::{abilities, accounts, colombo_today, cost_centres, locations, money_options, scoped, units};
use crate::http::handlers::bill_attachments::{self, NewAttachment};
use crate::http::handlers::bill_submissions;
use crate::http::handlers::bills::{self as bills_api, BillFilters, NewBill};
use crate::http::handlers::vendor_credits::{self as credits_api, NewVendorCredit};
use crate::http::handlers::vendor_payments::{self as payments_api, NewVendorPayment, PaymentFilters};
use crate::http::handlers::vendors::{self as vendors_api, EditVendor, NewVendor};
use crate::models::{Bill, BillKind, BillStatus, Module, User, Vendor, VendorCredit, VendorPaymentAllocation};

async fn vendors(user: &User) -> laravel::Result<Vec<Vendor>> {
    let Json(vendors) = vendors_api::index(Authenticated(user.clone())).await?;
    Ok(vendors)
}

pub async fn vendors_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Purchases/Vendors/Index",
        props! { vendors => vendors(&user).await?, can => abilities(&user, Module::Purchases).await? },
    ))
}

pub async fn store_vendor(user: Authenticated<User>, input: Valid<NewVendor>) -> laravel::Result<Redirect> {
    let (_, Json(vendor)) = vendors_api::store(user, input).await?;
    inertia::flash("toast", format!("{} added.", vendor.name))?;
    Ok(Redirect::back())
}

pub async fn update_vendor(
    user: Authenticated<User>,
    vendor: Vendor,
    input: Valid<EditVendor>,
) -> laravel::Result<Redirect> {
    let _ = vendors_api::update(user, vendor, input).await?;
    inertia::flash("toast", "Vendor updated.")?;
    Ok(Redirect::back())
}

pub async fn bills(
    Authenticated(user): Authenticated<User>,
    Query(mut filters): Query<BillFilters>,
    session: Session,
) -> laravel::Result<Page> {
    filters.business_unit_id = scoped(&session, filters.business_unit_id);
    filters.kind = Some(BillKind::Bill);
    let tab = if filters.open == Some(true) { "to_pay" } else { "all" };
    let Json(bills) = bills_api::index(Authenticated(user.clone()), Query(filters)).await?;
    Ok(inertia::render(
        "Purchases/Bills/Index",
        props! {
            bills,
            tab,
            vendors => vendors(&user).await?,
            units => units().await?,
            locations => locations().await?,
            accounts => accounts().await?,
            cost_centres => cost_centres().await?,
            money => money_options().await?,
            today => colombo_today()?,
            can => abilities(&user, Module::Purchases).await?,
        },
    ))
}

/// Quick expense entry: receipts paid on the spot from a bank account, petty cash or card, kept apart
/// from vendor bills that are paid later.
pub async fn expenses(
    Authenticated(user): Authenticated<User>,
    Query(mut filters): Query<BillFilters>,
    session: Session,
) -> laravel::Result<Page> {
    filters.business_unit_id = scoped(&session, filters.business_unit_id);
    filters.kind = Some(BillKind::Expense);
    let Json(expenses) = bills_api::index(Authenticated(user.clone()), Query(filters)).await?;
    Ok(inertia::render(
        "Purchases/Expenses/Index",
        props! {
            expenses,
            vendors => vendors(&user).await?,
            units => units().await?,
            locations => locations().await?,
            accounts => accounts().await?,
            cost_centres => cost_centres().await?,
            money => money_options().await?,
            today => colombo_today()?,
            can => abilities(&user, Module::Purchases).await?,
        },
    ))
}

pub async fn store_bill(user: Authenticated<User>, input: Valid<NewBill>) -> laravel::Result<Redirect> {
    let (_, Json(bill)) = bills_api::store(user, input).await?;
    inertia::flash(
        "toast",
        "Saved as a draft. Attach the receipt and send it for approval.",
    )?;
    Ok(Redirect::to(format!("/purchases/bills/{}", bill.id)))
}

pub async fn bill(Authenticated(user): Authenticated<User>, bill: Bill) -> laravel::Result<Page> {
    let Json(bill) = bills_api::show(Authenticated(user.clone()), bill).await?;
    let allocations = VendorPaymentAllocation::query()
        .filter(VendorPaymentAllocation::bill_id.eq(bill.id))
        .order_by(VendorPaymentAllocation::id)
        .get()
        .await?;
    let credits = VendorCredit::query()
        .filter(VendorCredit::bill_id.eq(bill.id))
        .order_by(VendorCredit::id)
        .get()
        .await?;
    Ok(inertia::render(
        "Purchases/Bills/Show",
        props! {
            bill,
            allocations,
            credits,
            units => units().await?,
            accounts => accounts().await?,
            cost_centres => cost_centres().await?,
            money => money_options().await?,
            locations => locations().await?,
            today => colombo_today()?,
            can => abilities(&user, Module::Purchases).await?,
        },
    ))
}

pub async fn attach_receipt(
    user: Authenticated<User>,
    bill: Bill,
    input: Valid<NewAttachment>,
) -> laravel::Result<Redirect> {
    let _ = bill_attachments::store(user, bill, input).await?;
    inertia::flash("toast", "Receipt attached.")?;
    Ok(Redirect::back())
}

pub async fn submit_bill(user: Authenticated<User>, bill: Bill) -> laravel::Result<Redirect> {
    let id = bill.id;
    let _ = bill_submissions::store(user, bill).await?;
    let bill = Bill::find_or_fail(id).await?;
    inertia::flash(
        "toast",
        if bill.status == BillStatus::PendingApproval {
            "Sent for approval.".to_string()
        } else {
            format!("Approved and posted as {}.", bill.number.unwrap_or_default())
        },
    )?;
    Ok(Redirect::back())
}

pub async fn store_credit(
    user: Authenticated<User>,
    bill: Bill,
    input: Valid<NewVendorCredit>,
) -> laravel::Result<Redirect> {
    let (_, Json(credit)) = credits_api::store(user, bill, input).await?;
    inertia::flash("toast", format!("Vendor credit {} recorded.", credit.number))?;
    Ok(Redirect::back())
}

pub async fn payments(
    Authenticated(user): Authenticated<User>,
    Query(mut filters): Query<PaymentFilters>,
    session: Session,
) -> laravel::Result<Page> {
    filters.business_unit_id = scoped(&session, filters.business_unit_id);
    let open = BillFilters {
        business_unit_id: filters.business_unit_id,
        kind: Some(BillKind::Bill),
        open: Some(true),
        ..BillFilters::default()
    };
    let Json(payments) = payments_api::index(Authenticated(user.clone()), Query(filters)).await?;
    let Json(bills) = bills_api::index(Authenticated(user.clone()), Query(open)).await?;
    let open_bills: Vec<Bill> = bills.items().to_vec();
    Ok(inertia::render(
        "Purchases/Payments/Index",
        props! {
            payments,
            open_bills,
            vendors => vendors(&user).await?,
            units => units().await?,
            locations => locations().await?,
            money => money_options().await?,
            today => colombo_today()?,
            can => abilities(&user, Module::Purchases).await?,
        },
    ))
}

pub async fn store_payment(user: Authenticated<User>, input: Valid<NewVendorPayment>) -> laravel::Result<Redirect> {
    let (_, Json(payment)) = payments_api::store(user, input).await?;
    inertia::flash("toast", format!("Payment {} recorded.", payment.number))?;
    Ok(Redirect::back())
}
