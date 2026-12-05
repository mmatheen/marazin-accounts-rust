//! Delivery channels the framework doesn't ship: a Sri Lankan SMS gateway, WhatsApp
//! templates and mobile push. Each has a `log` driver so nothing goes out until
//! credentials are configured.

use laravel::http::client;
use laravel::notification;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::config::services;

#[derive(Clone, Copy)]
pub struct Sms;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SmsText {
    pub text: String,
}

#[notification::channel(name = "sms_gateway")]
impl Sms {
    async fn send(phone: String, message: SmsText) -> laravel::Result<()> {
        let config = laravel::config().section::<services::SmsGateway>().clone();

        match config.driver.as_str() {
            "notify_lk" => {
                let (Some(user_id), Some(api_key)) = (&config.user_id, &config.api_key) else {
                    return Err(laravel::Error::msg(
                        "NOTIFY_LK_USER_ID and NOTIFY_LK_API_KEY must be set",
                    ));
                };
                let to = phone.trim_start_matches('+').to_string();
                client::post("https://app.notify.lk/api/v1/send")
                    .form([
                        ("user_id", user_id.as_str()),
                        ("api_key", api_key.as_str()),
                        ("sender_id", config.sender_id.as_str()),
                        ("to", to.as_str()),
                        ("message", message.text.as_str()),
                    ])
                    .ensure_successful()
                    .await?;
            }
            _ => tracing::info!(to = %phone, text = %message.text, "SMS (log driver)"),
        }

        Ok(())
    }

    fn check(message: &SmsText) -> laravel::Result<()> {
        if message.text.chars().count() > 621 {
            return Err(laravel::abort_with(500, "an SMS holds at most 621 characters"));
        }

        Ok(())
    }
}

#[derive(Clone, Copy)]
pub struct WhatsApp;

/// A pre-approved template message, the only kind WhatsApp lets a business start a
/// conversation with.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WhatsAppTemplate {
    pub template: String,
    pub language: String,
    pub parameters: Vec<String>,
    pub document: Option<WhatsAppDocument>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WhatsAppDocument {
    pub url: String,
    pub filename: String,
}

#[notification::channel(name = "whatsapp")]
impl WhatsApp {
    async fn send(phone: String, message: WhatsAppTemplate) -> laravel::Result<()> {
        let config = laravel::config().section::<services::WhatsApp>().clone();

        match config.driver.as_str() {
            "meta" => {
                let (Some(number_id), Some(token)) = (&config.phone_number_id, &config.access_token) else {
                    return Err(laravel::Error::msg(
                        "WHATSAPP_PHONE_NUMBER_ID and WHATSAPP_ACCESS_TOKEN must be set",
                    ));
                };
                client::post(format!(
                    "https://graph.facebook.com/{}/{number_id}/messages",
                    config.api_version
                ))
                .token(token)
                .json(cloud_api_body(&phone, &message))
                .ensure_successful()
                .await?;
            }
            _ => tracing::info!(to = %phone, template = %message.template, "WhatsApp (log driver)"),
        }

        Ok(())
    }
}

fn cloud_api_body(phone: &str, message: &WhatsAppTemplate) -> serde_json::Value {
    let mut components = Vec::new();
    if let Some(document) = &message.document {
        components.push(json!({
            "type": "header",
            "parameters": [{ "type": "document", "document": { "link": document.url, "filename": document.filename } }],
        }));
    }
    components.push(json!({
        "type": "body",
        "parameters": message.parameters.iter().map(|text| json!({ "type": "text", "text": text })).collect::<Vec<_>>(),
    }));

    json!({
        "messaging_product": "whatsapp",
        "to": phone.trim_start_matches('+'),
        "type": "template",
        "template": { "name": message.template, "language": { "code": message.language }, "components": components },
    })
}

#[derive(Clone, Copy)]
pub struct Push;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PushMessage {
    pub title: String,
    pub body: String,
    pub data: serde_json::Value,
}

#[notification::channel(name = "push")]
impl Push {
    async fn send(tokens: Vec<String>, message: PushMessage) -> laravel::Result<()> {
        let config = laravel::config().section::<services::Push>().clone();

        match config.driver.as_str() {
            "log" => {
                tracing::info!(devices = tokens.len(), title = %message.title, "Push (log driver)");
                Ok(())
            }
            other => Err(laravel::Error::msg(format!(
                "push driver `{other}` is not available yet"
            ))),
        }
    }
}
