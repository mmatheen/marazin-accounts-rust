//! Messages to students, staff, investors and approvers (spec 7.4). Other modules
//! build a `Contact` from their own records (a student, an employee) and send one of
//! these notifications to it.

pub mod channels;

use laravel::mail::{Address, Message};
use laravel::notification::{Mail, Receives, ReceivesMail, Selected};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use serde::Serialize;
use serde_json::json;

use channels::{Push, PushMessage, Sms, SmsText, WhatsApp, WhatsAppDocument, WhatsAppTemplate};

use crate::models::{Device, User};
use crate::support::reports::Cell;

/// Anyone the system messages, with the channels they have agreed to.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Contact {
    pub name: String,
    pub email: Option<String>,
    /// E.164, such as +94771234567.
    pub phone: Option<String>,
    pub prefers_email: bool,
    pub prefers_whatsapp: bool,
    pub push_tokens: Vec<String>,
}

impl Contact {
    /// A staff member, reachable by email and on every phone they signed in to the app with.
    pub async fn for_user(user: &User) -> laravel::Result<Contact> {
        let push_tokens = Device::query()
            .filter(Device::user_id.eq(user.id))
            .pluck(Device::push_token)
            .await?;

        Ok(Contact {
            name: user.name.clone(),
            email: Some(user.email.clone()),
            prefers_email: true,
            push_tokens,
            ..Contact::default()
        })
    }
}

impl ReceivesMail for Contact {
    fn mail_address(&self) -> Option<Address> {
        self.email
            .as_deref()
            .map(|email| Address::new(email).with_name(&self.name))
    }
}

impl Receives<Sms> for Contact {
    fn route(&self) -> Option<String> {
        self.phone.clone()
    }
}

impl Receives<WhatsApp> for Contact {
    fn route(&self) -> Option<String> {
        self.phone.clone().filter(|_| self.prefers_whatsapp)
    }
}

impl Receives<Push> for Contact {
    fn route(&self) -> Option<Vec<String>> {
        Some(self.push_tokens.clone()).filter(|tokens| !tokens.is_empty())
    }
}

/// A fee or invoice payment receipt: SMS with the invoice link, and WhatsApp when
/// the payer has opted in.
pub struct PaymentReceipt {
    pub receipt_number: String,
    pub amount: Decimal,
    pub invoice_url: String,
}

#[laravel::notification]
impl PaymentReceipt {
    #[via(Sms)]
    fn sms(&self, contact: &Contact) -> SmsText {
        SmsText {
            text: format!(
                "Dear {}, we received LKR {} (receipt {}). Thank you. Invoice: {}",
                first_name(&contact.name),
                Cell::Money(self.amount.clone()).display(),
                self.receipt_number,
                self.invoice_url
            ),
        }
    }

    #[via(WhatsApp)]
    fn whatsapp(&self, contact: &Contact) -> WhatsAppTemplate {
        WhatsAppTemplate {
            template: "payment_receipt".into(),
            language: "en".into(),
            parameters: vec![
                first_name(&contact.name).into(),
                Cell::Money(self.amount.clone()).display(),
                self.receipt_number.clone(),
                self.invoice_url.clone(),
            ],
            document: None,
        }
    }
}

/// A reminder that an instalment falls due.
pub struct InstalmentReminder {
    pub amount: Decimal,
    pub due_on: Date,
    pub invoice_url: String,
}

#[laravel::notification]
impl InstalmentReminder {
    #[via(Sms)]
    fn sms(&self, contact: &Contact) -> SmsText {
        SmsText {
            text: format!(
                "Dear {}, your instalment of LKR {} is due on {}. Pay or view: {}",
                first_name(&contact.name),
                Cell::Money(self.amount.clone()).display(),
                self.due_on.strftime("%d %b %Y"),
                self.invoice_url
            ),
        }
    }
}

/// A payslip is ready: by email when the employee wants it (spec 7.4: optional per
/// person) and by WhatsApp with the PDF attached when they've opted in.
pub struct PayslipReady {
    pub month: Date,
    pub payslip_url: String,
}

#[laravel::notification]
impl PayslipReady {
    fn mail(&self, contact: &Contact) -> Message {
        Message::new()
            .subject(format!("Your payslip for {}", self.month.strftime("%B %Y")))
            .text(format!(
                "Dear {},\n\nYour payslip for {} is ready: {}\n\nMarazin Accounts",
                first_name(&contact.name),
                self.month.strftime("%B %Y"),
                self.payslip_url
            ))
    }

    #[via(WhatsApp)]
    fn whatsapp(&self, contact: &Contact) -> WhatsAppTemplate {
        WhatsAppTemplate {
            template: "payslip_ready".into(),
            language: "en".into(),
            parameters: vec![
                first_name(&contact.name).into(),
                self.month.strftime("%B %Y").to_string(),
            ],
            document: Some(WhatsAppDocument {
                url: self.payslip_url.clone(),
                filename: format!("payslip-{}.pdf", self.month.strftime("%Y-%m")),
            }),
        }
    }

    fn channels(&self, contact: &Contact, channels: &mut Selected<Self, Contact>) {
        if contact.prefers_email {
            channels.add(Mail);
        }
        if contact.prefers_whatsapp {
            channels.add(WhatsApp);
        }
    }
}

/// An investor's monthly statement is ready to view.
pub struct InvestorStatementReady {
    pub month: Date,
    pub statement_url: String,
}

#[laravel::notification]
impl InvestorStatementReady {
    fn mail(&self, contact: &Contact) -> Message {
        Message::new()
            .subject(format!("Investor statement for {}", self.month.strftime("%B %Y")))
            .text(format!(
                "Dear {},\n\nYour statement for {} is ready: {}\n\nMarazin Accounts",
                first_name(&contact.name),
                self.month.strftime("%B %Y"),
                self.statement_url
            ))
    }
}

/// Tells approvers on their phones that something is waiting for them.
pub struct ApprovalNeeded {
    pub approval_request_id: u64,
    pub summary: String,
    pub amount: Decimal,
}

#[laravel::notification]
impl ApprovalNeeded {
    #[via(Push)]
    fn push(&self, _contact: &Contact) -> PushMessage {
        PushMessage {
            title: "Approval needed".into(),
            body: format!("{} (LKR {})", self.summary, Cell::Money(self.amount.clone()).display()),
            data: json!({ "type": "approval", "approval_request_id": self.approval_request_id }),
        }
    }
}

fn first_name(name: &str) -> &str {
    name.split_whitespace().next().unwrap_or(name)
}
