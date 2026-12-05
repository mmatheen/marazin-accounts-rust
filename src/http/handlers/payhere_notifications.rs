use laravel::config::Section;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;

use crate::config::services::PayHere;
use crate::events::OnlinePaymentReceived;
use crate::models::{OnlinePayment, PaymentStatus};
use crate::support::payhere;

#[laravel::input]
#[validate(anyone)]
pub struct Notification {
    #[validate(required)]
    merchant_id: String,
    #[validate(required)]
    order_id: String,
    payment_id: Option<String>,
    #[validate(required)]
    payhere_amount: String,
    #[validate(required)]
    payhere_currency: String,
    #[validate(required)]
    status_code: String,
    #[validate(required)]
    md5sig: String,
    method: Option<String>,
    status_message: Option<String>,
}

/// PayHere's server-to-server callback (`notify_url`). It is the only trusted source
/// of a payment's outcome; the browser return URL is not.
pub async fn store(config: Section<PayHere>, Valid(input): Valid<Notification>) -> laravel::Result<StatusCode> {
    let genuine = payhere::is_genuine(
        &config,
        &input.merchant_id,
        &input.order_id,
        &input.payhere_amount,
        &input.payhere_currency,
        &input.status_code,
        &input.md5sig,
    );
    let (true, Some(status)) = (genuine, payhere::status(&input.status_code)) else {
        tracing::warn!(order = %input.order_id, "Rejected a PayHere notification with a bad signature");
        return Ok(StatusCode::BAD_REQUEST);
    };
    let amount: Decimal = input.payhere_amount.parse().map_err(|_| laravel::abort(400))?;

    let payload = serde_json::json!({
        "payment_id": input.payment_id,
        "method": input.method,
        "status_code": input.status_code,
        "status_message": input.status_message,
    });
    let payment = OnlinePayment::update_or_create(
        OnlinePayment::gateway.eq("payhere") & OnlinePayment::order_id.eq(&input.order_id),
        create!(OnlinePayment {
            payment_id: input.payment_id.clone(),
            amount,
            currency: &input.payhere_currency,
            status,
            method: input.method.clone(),
            payload,
            ..
        }),
    )
    .await?;

    if status == PaymentStatus::Success {
        OnlinePaymentReceived {
            online_payment_id: payment.id,
        }
        .dispatch()
        .await?;
    }

    Ok(StatusCode::OK)
}
