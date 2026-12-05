use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// The SMS gateway for receipts and reminders. `log` writes messages to the log;
/// `notify_lk` sends through Notify.lk (guess at provider: confirm which gateway Marazin uses).
#[derive(Debug, Clone, Section)]
pub struct SmsGateway {
    #[env("SMS_GATEWAY_DRIVER", default = "log")]
    pub driver: String,
    #[env("NOTIFY_LK_USER_ID")]
    pub user_id: Option<String>,
    #[env("NOTIFY_LK_API_KEY")]
    pub api_key: Option<String>,
    #[env("NOTIFY_LK_SENDER_ID", default = "NotifyDEMO")]
    pub sender_id: String,
}

/// WhatsApp Business messages through approved templates. `log` or `meta` (the
/// WhatsApp Cloud API). The provider is still an open input (spec 9, item 15).
#[derive(Debug, Clone, Section)]
pub struct WhatsApp {
    #[env("WHATSAPP_DRIVER", default = "log")]
    pub driver: String,
    #[env("WHATSAPP_PHONE_NUMBER_ID")]
    pub phone_number_id: Option<String>,
    #[env("WHATSAPP_ACCESS_TOKEN")]
    pub access_token: Option<String>,
    #[env("WHATSAPP_API_VERSION", default = "v21.0")]
    pub api_version: String,
}

/// Mobile push for approvals and alerts. Only `log` exists today; Firebase Cloud
/// Messaging needs a service account before it can be wired in.
#[derive(Debug, Clone, Section)]
pub struct Push {
    #[env("PUSH_DRIVER", default = "log")]
    pub driver: String,
}

/// PayHere online fee collection. Sandbox by default.
#[derive(Debug, Clone, Section)]
pub struct PayHere {
    #[env("PAYHERE_MERCHANT_ID")]
    pub merchant_id: Option<String>,
    #[env("PAYHERE_MERCHANT_SECRET")]
    pub merchant_secret: Option<String>,
    #[env("PAYHERE_SANDBOX", default = true)]
    pub sandbox: bool,
}
