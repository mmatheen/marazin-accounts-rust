//! PayHere checkout signing and payment-notification checks. Formulas follow
//! PayHere's Checkout API docs; confirm against the sandbox before going live.

use laravel::numeric::Decimal;
use md5::{Digest, Md5};
use serde::Serialize;

use crate::config::services::PayHere;
use crate::models::PaymentStatus;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Checkout {
    pub action: &'static str,
    pub merchant_id: String,
    pub order_id: String,
    pub amount: String,
    pub currency: String,
    pub hash: String,
}

/// The signed fields a payment page posts to PayHere's checkout.
pub fn checkout(config: &PayHere, order_id: &str, amount: &Decimal, currency: &str) -> laravel::Result<Checkout> {
    let (merchant_id, secret) = credentials(config)?;
    let amount = amount.round(2).with_scale(2).to_string();
    let hash = upper_md5(&format!(
        "{merchant_id}{order_id}{amount}{currency}{}",
        upper_md5(secret)
    ));

    Ok(Checkout {
        action: if config.sandbox {
            "https://sandbox.payhere.lk/pay/checkout"
        } else {
            "https://www.payhere.lk/pay/checkout"
        },
        merchant_id: merchant_id.to_string(),
        order_id: order_id.to_string(),
        amount,
        currency: currency.to_string(),
        hash,
    })
}

/// Whether a notification really came from PayHere for our merchant account.
pub fn is_genuine(
    config: &PayHere,
    merchant_id: &str,
    order_id: &str,
    amount: &str,
    currency: &str,
    status_code: &str,
    md5sig: &str,
) -> bool {
    let Ok((expected_merchant, secret)) = credentials(config) else {
        return false;
    };
    let expected = upper_md5(&format!(
        "{merchant_id}{order_id}{amount}{currency}{status_code}{}",
        upper_md5(secret)
    ));

    merchant_id == expected_merchant && expected.as_bytes() == md5sig.as_bytes()
}

pub fn status(code: &str) -> Option<PaymentStatus> {
    match code {
        "2" => Some(PaymentStatus::Success),
        "0" => Some(PaymentStatus::Pending),
        "-1" => Some(PaymentStatus::Cancelled),
        "-2" => Some(PaymentStatus::Failed),
        "-3" => Some(PaymentStatus::ChargedBack),
        _ => None,
    }
}

fn credentials(config: &PayHere) -> laravel::Result<(&str, &str)> {
    match (&config.merchant_id, &config.merchant_secret) {
        (Some(id), Some(secret)) => Ok((id, secret)),
        _ => Err(laravel::Error::msg(
            "PAYHERE_MERCHANT_ID and PAYHERE_MERCHANT_SECRET must be set",
        )),
    }
}

pub fn upper_md5(text: &str) -> String {
    hex::encode_upper(Md5::digest(text.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> PayHere {
        PayHere {
            merchant_id: Some("1211149".into()),
            merchant_secret: Some("secret".into()),
            sandbox: true,
        }
    }

    #[test]
    fn checkout_hashes_the_amount_with_two_decimals() {
        let checkout = checkout(&config(), "INV-1", &"1500".parse().unwrap(), "LKR").unwrap();

        assert_eq!(checkout.amount, "1500.00");
        assert_eq!(
            checkout.hash,
            upper_md5(&format!("1211149INV-11500.00LKR{}", upper_md5("secret")))
        );
        assert_eq!(checkout.action, "https://sandbox.payhere.lk/pay/checkout");
    }

    #[test]
    fn notifications_are_checked_against_the_secret() {
        let sig = upper_md5(&format!("1211149INV-11500.00LKR2{}", upper_md5("secret")));

        assert!(is_genuine(&config(), "1211149", "INV-1", "1500.00", "LKR", "2", &sig));
        assert!(!is_genuine(&config(), "1211149", "INV-1", "15000.00", "LKR", "2", &sig));
        assert!(!is_genuine(&config(), "9999999", "INV-1", "1500.00", "LKR", "2", &sig));
    }
}
