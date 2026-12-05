use app::approvals::{self, NewApproval};
use app::models::{
    ApprovalRule, ApprovalRuleLevel, BusinessUnit, Device, Platform, Role, RoleAssignment, TransactionType, User,
};
use app::notifications::channels::{Push, Sms, WhatsApp};
use app::notifications::{ApprovalNeeded, Contact, PaymentReceipt, PayslipReady};
use laravel::http::client;
use laravel::model::create;
use laravel::notification;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

fn student(prefers_whatsapp: bool) -> Contact {
    Contact {
        name: "Fathima Rizna".into(),
        phone: Some("+94771234567".into()),
        prefers_whatsapp,
        ..Contact::default()
    }
}

fn receipt() -> PaymentReceipt {
    PaymentReceipt {
        receipt_number: "RC-1042".into(),
        amount: Decimal::from(15_000),
        invoice_url: "https://accounts.example/i/abc".into(),
    }
}

#[laravel::test]
async fn receipts_go_by_sms_and_by_whatsapp_only_when_opted_in(_app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();

    notification::to(&student(false)).send(receipt()).await?;
    notification::to(&student(true)).send(receipt()).await?;

    let sent = notifications.sent::<PaymentReceipt>();
    assert_eq!(sent.len(), 2);
    assert!(
        sent[0]
            .message::<Sms>()
            .is_some_and(|sms| sms.text.contains("LKR 15,000.00") && sms.text.contains("RC-1042"))
    );
    assert!(sent[0].message::<WhatsApp>().is_none());
    assert!(
        sent[1]
            .message::<WhatsApp>()
            .is_some_and(|message| message.template == "payment_receipt")
    );

    Ok(())
}

#[laravel::test]
async fn payslips_respect_each_persons_channels(_app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();
    let payslip = || PayslipReady {
        month: laravel::time::civil::date(2026, 11, 1),
        payslip_url: "https://x/p.pdf".into(),
    };

    let email_only = Contact {
        name: "Kasun".into(),
        email: Some("kasun@example.com".into()),
        prefers_email: true,
        ..Contact::default()
    };
    let whatsapp_only = Contact {
        name: "Ayesha".into(),
        phone: Some("+94770000000".into()),
        prefers_whatsapp: true,
        ..Contact::default()
    };

    notification::to(&email_only).send(payslip()).await?;
    notification::to(&whatsapp_only).send(payslip()).await?;

    let sent = notifications.sent::<PayslipReady>();
    assert!(
        sent[0]
            .mail()
            .is_some_and(|mail| mail.subject() == "Your payslip for November 2026")
    );
    assert!(sent[0].message::<WhatsApp>().is_none());
    assert!(sent[1].mail().is_none());
    assert!(
        sent[1]
            .message::<WhatsApp>()
            .is_some_and(|m| m.document.as_ref().is_some_and(|d| d.filename == "payslip-2026-11.pdf"))
    );

    Ok(())
}

fn app_with_live_gateways() -> Application {
    app::testing::configure()
        .with_envs([
            ("SMS_GATEWAY_DRIVER", "notify_lk"),
            ("NOTIFY_LK_USER_ID", "123"),
            ("NOTIFY_LK_API_KEY", "secret"),
            ("NOTIFY_LK_SENDER_ID", "Marazin"),
            ("WHATSAPP_DRIVER", "meta"),
            ("WHATSAPP_PHONE_NUMBER_ID", "555"),
            ("WHATSAPP_ACCESS_TOKEN", "token"),
        ])
        .create()
}

#[laravel::test(app = app_with_live_gateways)]
async fn the_gateways_receive_what_their_apis_expect(_app: Application) -> laravel::Result<()> {
    let http = client::fake();

    notification::to(&student(true)).send(receipt()).await?;

    http.assert_sent(|request| {
        request.url() == "https://app.notify.lk/api/v1/send"
            && request.data()["to"] == "94771234567"
            && request.data()["sender_id"] == "Marazin"
    });
    http.assert_sent(|request| {
        request.url() == "https://graph.facebook.com/v21.0/555/messages"
            && request.has_header("authorization", "Bearer token")
            && request.data()["template"]["name"] == "payment_receipt"
    });

    Ok(())
}

#[laravel::test]
async fn approvers_get_a_push_when_something_waits_for_them(_app: Application) -> laravel::Result<()> {
    let academy = BusinessUnit::first_where(BusinessUnit::code.eq("MA")).await?.unwrap();
    let finance_role = Role::first_where(Role::name.eq("Head of Finance")).await?.unwrap();
    let rule = create!(ApprovalRule {
        transaction_type: TransactionType::Refund,
        business_unit_id: academy.id,
        is_active: true
    })
    .await?;
    create!(ApprovalRuleLevel {
        approval_rule_id: rule.id,
        level: 1,
        role_id: finance_role.id
    })
    .await?;

    let requester = User::factory().create().await?;
    let approver = User::factory().create().await?;
    create!(RoleAssignment {
        user_id: approver.id,
        role_id: finance_role.id
    })
    .await?;
    create!(Device {
        user_id: approver.id,
        platform: Platform::Android,
        push_token: "fcm-token-1"
    })
    .await?;

    let notifications = notification::fake();

    approvals::submit(
        &requester,
        NewApproval {
            transaction_type: TransactionType::Refund,
            business_unit_id: academy.id,
            amount: Decimal::from(25_000),
            subject_type: "refund".into(),
            subject_id: None,
            summary: "Refund for batch 12 dropout".into(),
            payload: json!({}),
        },
    )
    .await?;

    notifications.assert_sent_where::<ApprovalNeeded>(|sent| {
        sent.message::<Push>()
            .is_some_and(|push| push.body.contains("Refund for batch 12 dropout"))
    });

    Ok(())
}
