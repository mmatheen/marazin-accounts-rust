use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::{bank_accounts, batch_choices};
use crate::http::handlers::academy::batch_transfers::{self as transfers_api, BatchTransfer};
use crate::http::handlers::academy::discounts::{self as discounts_api, RequestDiscount};
use crate::http::handlers::academy::enrolment_dropouts::{self as dropouts_api, Dropout};
use crate::http::handlers::academy::enrolments::{self as api, EnrolStudent};
use crate::http::handlers::academy::payments::{self as payments_api, RecordPayment};
use crate::http::handlers::academy::refunds::{self as refunds_api, RequestRefund};
use crate::models::User;
use crate::models::academy::{Batch, Enrolment, Student};

/// The enrolment's account: invoice, instalments, receipts, discounts and refunds, with the forms that act on it.
pub async fn show(Authenticated(user): Authenticated<User>, enrolment: Enrolment) -> laravel::Result<Page> {
    let student = Student::find_or_fail(enrolment.student_id).await?;
    let batch = Batch::find_or_fail(enrolment.batch_id).await?;
    let Json(account) = api::show(Authenticated(user), enrolment).await?;

    Ok(inertia::render(
        "Academy/Enrolments/Show",
        props! {
            account,
            student,
            batch,
            batches => batch_choices().await?,
            bank_accounts => bank_accounts().await?,
        },
    ))
}

pub async fn store(user: Authenticated<User>, input: Valid<EnrolStudent>) -> laravel::Result<Redirect> {
    let (_, Json(account)) = api::store(user, input).await?;
    inertia::flash("toast", format!("Enrolled. Invoice {} issued.", account.invoice.number))?;

    Ok(Redirect::to(format!("/academy/enrolments/{}", account.enrolment.id)))
}

pub async fn store_payment(user: Authenticated<User>, input: Valid<RecordPayment>) -> laravel::Result<Redirect> {
    let (_, Json(payment)) = payments_api::store(user, input).await?;
    inertia::flash("toast", format!("Receipt {} recorded.", payment.number))?;

    Ok(Redirect::back())
}

pub async fn store_discount(user: Authenticated<User>, input: Valid<RequestDiscount>) -> laravel::Result<Redirect> {
    let (_, Json(discount)) = discounts_api::store(user, input).await?;
    let message = match discount.applied_at {
        Some(_) => "Discount applied.",
        None => "Discount sent for approval.",
    };
    inertia::flash("toast", message)?;

    Ok(Redirect::back())
}

pub async fn store_refund(user: Authenticated<User>, input: Valid<RequestRefund>) -> laravel::Result<Redirect> {
    let _ = refunds_api::store(user, input).await?;
    inertia::flash("toast", "Refund requested. It waits for approval.")?;

    Ok(Redirect::back())
}

pub async fn store_dropout(
    user: Authenticated<User>,
    enrolment: Enrolment,
    input: Valid<Dropout>,
) -> laravel::Result<Redirect> {
    let _ = dropouts_api::store(user, enrolment, input).await?;
    inertia::flash(
        "toast",
        "Marked as dropped out. The remaining balance is flagged uncollectable.",
    )?;

    Ok(Redirect::back())
}

pub async fn store_transfer(
    user: Authenticated<User>,
    enrolment: Enrolment,
    input: Valid<BatchTransfer>,
) -> laravel::Result<Redirect> {
    let (_, Json(account)) = transfers_api::store(user, enrolment, input).await?;
    inertia::flash(
        "toast",
        format!("Transferred. New invoice {} issued.", account.invoice.number),
    )?;

    Ok(Redirect::to(format!("/academy/enrolments/{}", account.enrolment.id)))
}
