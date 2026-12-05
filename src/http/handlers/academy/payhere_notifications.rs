use laravel::config::Section;
use laravel::prelude::*;
use md5::{Digest, Md5};

use crate::actions::academy::payments::{self, NewPayment};
use crate::config::academy::Academy;
use crate::models::academy::{Invoice, PaymentMethod};

/// PayHere's server-to-server notification, posted as a form to the notify URL. The checkout sends
/// the invoice number as `order_id`.
#[laravel::input]
#[validate(anyone)]
pub struct PayhereNotification {
    #[validate(required)]
    merchant_id: String,
    #[validate(required)]
    order_id: String,
    #[validate(required)]
    payment_id: String,
    #[validate(required)]
    payhere_amount: String,
    #[validate(required)]
    payhere_currency: String,
    #[validate(required)]
    status_code: String,
    #[validate(required)]
    md5sig: String,
}

const SUCCESS: &str = "2";

/// Matches a successful online payment to the student's invoice and issues the receipt (spec 5.3).
/// PayHere may notify more than once; the payment id makes repeats harmless.
pub async fn store(
    academy: Section<Academy>,
    Valid(notice): Valid<PayhereNotification>,
) -> laravel::Result<StatusCode> {
    let (Some(merchant_id), Some(secret)) = (&academy.payhere_merchant_id, &academy.payhere_merchant_secret) else {
        return Err(laravel::abort_with(503, "PayHere is not configured."));
    };

    laravel::abort_unless(
        notice.merchant_id == *merchant_id && notice.md5sig == signature(&notice, secret),
        403,
    )?;

    if notice.status_code != SUCCESS || notice.payhere_currency != "LKR" {
        return Ok(StatusCode::OK);
    }

    let invoice = Invoice::query()
        .filter(Invoice::number.eq(&notice.order_id))
        .first_or_fail()
        .await?;
    let amount_cents = cents(&notice.payhere_amount).ok_or_else(|| laravel::abort(422))?;

    let payment = payments::record(
        None,
        NewPayment {
            enrolment_id: invoice.enrolment_id,
            received_on: laravel::time::today(),
            amount_cents,
            method: PaymentMethod::Payhere,
            reference: Some(notice.payment_id.clone()),
            bank_account_id: None,
            payhere_payment_id: Some(notice.payment_id.clone()),
        },
    )
    .await?;

    if let Err(error) = payments::send_receipt(&payment).await {
        laravel::report(error);
    }

    Ok(StatusCode::OK)
}

/// `UPPER(MD5(merchant_id . order_id . payhere_amount . payhere_currency . status_code . UPPER(MD5(secret))))`,
/// as PayHere's checkout documentation gives it.
pub fn signature(notice: &PayhereNotification, secret: &str) -> String {
    let hashed_secret = hex(&Md5::digest(secret.as_bytes())).to_uppercase();
    let payload = format!(
        "{}{}{}{}{}{}",
        notice.merchant_id,
        notice.order_id,
        notice.payhere_amount,
        notice.payhere_currency,
        notice.status_code,
        hashed_secret
    );

    hex(&Md5::digest(payload.as_bytes())).to_uppercase()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Reads `"1500.00"` as 150000 cents.
fn cents(amount: &str) -> Option<i64> {
    let (rupees, fraction) = amount.split_once('.').unwrap_or((amount, "0"));
    let fraction = format!("{fraction:0<2}");

    if fraction.len() != 2 {
        return None;
    }

    Some(rupees.parse::<i64>().ok()? * 100 + fraction.parse::<i64>().ok()?)
}

#[cfg(test)]
mod tests {
    use super::cents;

    #[test]
    fn amounts_are_read_in_cents() {
        assert_eq!(cents("1500.00"), Some(150_000));
        assert_eq!(cents("1500.5"), Some(150_050));
        assert_eq!(cents("20"), Some(2_000));
        assert_eq!(cents("1.234"), None);
    }
}
