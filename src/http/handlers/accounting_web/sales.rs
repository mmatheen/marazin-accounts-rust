use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::{abilities, accounts, colombo_today, locations, money_options, scoped, units};
use crate::http::handlers::client_payments::{self as payments_api, NewPayment, PaymentFilters};
use crate::http::handlers::client_refunds::{self as refunds_api, NewRefund};
use crate::http::handlers::client_statements::{self as statements_api, StatementPeriod};
use crate::http::handlers::clients::{self as clients_api, EditClient, NewClient};
use crate::http::handlers::credit_notes::{self as credit_notes_api, NewCreditNote};
use crate::http::handlers::invoice_issues;
use crate::http::handlers::invoice_voids::{self, VoidInput};
use crate::http::handlers::invoices::{self as invoices_api, EditInvoice, InvoiceFilters, NewInvoice};
use crate::http::handlers::projects::{self as projects_api, EditProject, NewProject};
use crate::http::handlers::quotation_conversions::{self, Conversion};
use crate::http::handlers::quotation_submissions;
use crate::http::handlers::quotations::{self as quotations_api, NewQuotation, QuotationFilters};
use crate::http::handlers::recurring_invoices::{self as recurring_api, EditSchedule, NewSchedule};
use crate::models::{
    ApprovalStatus, Client, ClientPaymentAllocation, ClientRefund, CreditNote, Invoice, Module, Project, Quotation,
    RecurringInvoice, User,
};

async fn clients(user: &User) -> laravel::Result<Vec<Client>> {
    let Json(clients) = clients_api::index(Authenticated(user.clone())).await?;
    Ok(clients)
}

pub async fn invoices(
    Authenticated(user): Authenticated<User>,
    Query(mut filters): Query<InvoiceFilters>,
    session: Session,
) -> laravel::Result<Page> {
    filters.business_unit_id = scoped(&session, filters.business_unit_id);
    let Json(invoices) = invoices_api::index(Authenticated(user.clone()), Query(filters)).await?;
    Ok(inertia::render(
        "Sales/Invoices/Index",
        props! {
            invoices,
            clients => clients(&user).await?,
            units => units().await?,
            locations => locations().await?,
            accounts => accounts().await?,
            can => abilities(&user, Module::Billing).await?,
        },
    ))
}

pub async fn store_invoice(user: Authenticated<User>, input: Valid<NewInvoice>) -> laravel::Result<Redirect> {
    let (_, Json(invoice)) = invoices_api::store(user, input).await?;
    inertia::flash("toast", "Draft invoice saved.")?;
    Ok(Redirect::to(format!("/sales/invoices/{}", invoice.id)))
}

pub async fn invoice(Authenticated(user): Authenticated<User>, invoice: Invoice) -> laravel::Result<Page> {
    let Json(invoice) = invoices_api::show(Authenticated(user.clone()), invoice).await?;
    let allocations = ClientPaymentAllocation::query()
        .filter(ClientPaymentAllocation::invoice_id.eq(invoice.id))
        .order_by(ClientPaymentAllocation::id)
        .get()
        .await?;
    let credit_notes = CreditNote::query()
        .filter(CreditNote::invoice_id.eq(invoice.id))
        .order_by(CreditNote::id)
        .get()
        .await?;
    let refunds = ClientRefund::query()
        .filter(ClientRefund::invoice_id.eq(invoice.id))
        .order_by(ClientRefund::id)
        .get()
        .await?;
    Ok(inertia::render(
        "Sales/Invoices/Show",
        props! {
            invoice,
            allocations,
            credit_notes,
            refunds,
            accounts => accounts().await?,
            money => money_options().await?,
            locations => locations().await?,
            today => colombo_today()?,
            can => abilities(&user, Module::Billing).await?,
        },
    ))
}

pub async fn update_invoice(
    user: Authenticated<User>,
    invoice: Invoice,
    input: Valid<EditInvoice>,
) -> laravel::Result<Redirect> {
    let _ = invoices_api::update(user, invoice, input).await?;
    inertia::flash("toast", "Invoice lines saved.")?;
    Ok(Redirect::back())
}

pub async fn issue_invoice(user: Authenticated<User>, invoice: Invoice) -> laravel::Result<Redirect> {
    let Json(invoice) = invoice_issues::store(user, invoice).await?;
    inertia::flash(
        "toast",
        format!("Invoice {} issued.", invoice.number.unwrap_or_default()),
    )?;
    Ok(Redirect::back())
}

pub async fn void_invoice(
    user: Authenticated<User>,
    invoice: Invoice,
    input: Valid<VoidInput>,
) -> laravel::Result<Redirect> {
    let _ = invoice_voids::store(user, invoice, input).await?;
    inertia::flash("toast", "Invoice voided.")?;
    Ok(Redirect::back())
}

pub async fn store_credit_note(
    user: Authenticated<User>,
    invoice: Invoice,
    input: Valid<NewCreditNote>,
) -> laravel::Result<Redirect> {
    let (_, Json(note)) = credit_notes_api::store(user, invoice, input).await?;
    inertia::flash("toast", format!("Credit note {} issued.", note.number))?;
    Ok(Redirect::back())
}

pub async fn store_refund(
    user: Authenticated<User>,
    invoice: Invoice,
    input: Valid<NewRefund>,
) -> laravel::Result<Redirect> {
    let (_, Json(refund)) = refunds_api::store(user, invoice, input).await?;
    let refund = refund.fresh().await?.unwrap_or(refund);
    inertia::flash(
        "toast",
        if refund.status == crate::models::RefundStatus::Paid {
            "Refund paid."
        } else {
            "Refund sent for approval."
        },
    )?;
    Ok(Redirect::back())
}

pub async fn payments(
    Authenticated(user): Authenticated<User>,
    Query(mut filters): Query<PaymentFilters>,
    session: Session,
) -> laravel::Result<Page> {
    filters.business_unit_id = scoped(&session, filters.business_unit_id);
    let unit = filters.business_unit_id;
    let Json(payments) = payments_api::index(Authenticated(user.clone()), Query(filters)).await?;
    let open = InvoiceFilters {
        business_unit_id: unit,
        open: Some(true),
        ..InvoiceFilters::default()
    };
    let Json(open) = invoices_api::index(Authenticated(user.clone()), Query(open)).await?;
    let open_invoices: Vec<Invoice> = open.items().to_vec();
    Ok(inertia::render(
        "Sales/Payments/Index",
        props! {
            payments,
            open_invoices,
            clients => clients(&user).await?,
            units => units().await?,
            locations => locations().await?,
            money => money_options().await?,
            today => colombo_today()?,
            can => abilities(&user, Module::Billing).await?,
        },
    ))
}

pub async fn store_payment(user: Authenticated<User>, input: Valid<NewPayment>) -> laravel::Result<Redirect> {
    let (_, Json(payment)) = payments_api::store(user, input).await?;
    inertia::flash("toast", format!("Receipt {} recorded.", payment.number))?;
    Ok(Redirect::back())
}

pub async fn clients_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Sales/Clients/Index",
        props! {
            clients => clients(&user).await?,
            units => units().await?,
            can => abilities(&user, Module::Billing).await?,
        },
    ))
}

pub async fn store_client(user: Authenticated<User>, input: Valid<NewClient>) -> laravel::Result<Redirect> {
    let (_, Json(client)) = clients_api::store(user, input).await?;
    inertia::flash("toast", format!("{} added.", client.name))?;
    Ok(Redirect::to(format!("/sales/clients/{}", client.id)))
}

pub async fn client(
    Authenticated(user): Authenticated<User>,
    client: Client,
    Query(period): Query<StatementPeriod>,
) -> laravel::Result<Page> {
    let Json(statement) = statements_api::show(Authenticated(user.clone()), client.clone(), Query(period)).await?;
    let Json(client) = clients_api::show(Authenticated(user.clone()), client).await?;
    Ok(inertia::render(
        "Sales/Clients/Show",
        props! { client, statement, can => abilities(&user, Module::Billing).await? },
    ))
}

pub async fn update_client(
    user: Authenticated<User>,
    client: Client,
    input: Valid<EditClient>,
) -> laravel::Result<Redirect> {
    let _ = clients_api::update(user, client, input).await?;
    inertia::flash("toast", "Client updated.")?;
    Ok(Redirect::back())
}

pub async fn quotations(
    Authenticated(user): Authenticated<User>,
    Query(mut filters): Query<QuotationFilters>,
    session: Session,
) -> laravel::Result<Page> {
    filters.business_unit_id = scoped(&session, filters.business_unit_id);
    let Json(quotations) = quotations_api::index(Authenticated(user.clone()), Query(filters)).await?;
    Ok(inertia::render(
        "Sales/Quotations/Index",
        props! {
            quotations,
            clients => clients(&user).await?,
            units => units().await?,
            locations => locations().await?,
            accounts => accounts().await?,
            today => colombo_today()?,
            can => abilities(&user, Module::Billing).await?,
        },
    ))
}

pub async fn store_quotation(user: Authenticated<User>, input: Valid<NewQuotation>) -> laravel::Result<Redirect> {
    let (_, Json(quotation)) = quotations_api::store(user, input).await?;
    inertia::flash("toast", format!("Quotation {} saved as a draft.", quotation.number))?;
    Ok(Redirect::back())
}

pub async fn submit_quotation(user: Authenticated<User>, quotation: Quotation) -> laravel::Result<Redirect> {
    let (_, Json(request)) = quotation_submissions::store(user, quotation).await?;
    inertia::flash(
        "toast",
        if request.status == ApprovalStatus::Approved {
            "Quotation approved."
        } else {
            "Quotation sent for approval."
        },
    )?;
    Ok(Redirect::back())
}

pub async fn convert_quotation(
    user: Authenticated<User>,
    quotation: Quotation,
    input: Valid<Conversion>,
) -> laravel::Result<Redirect> {
    let (_, Json(invoice)) = quotation_conversions::store(user, quotation, input).await?;
    inertia::flash("toast", "Quotation turned into a draft invoice.")?;
    Ok(Redirect::to(format!("/sales/invoices/{}", invoice.id)))
}

pub async fn recurring(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let Json(schedules) = recurring_api::index(Authenticated(user.clone())).await?;
    Ok(inertia::render(
        "Sales/Recurring/Index",
        props! {
            schedules,
            clients => clients(&user).await?,
            units => units().await?,
            locations => locations().await?,
            accounts => accounts().await?,
            today => colombo_today()?,
            can => abilities(&user, Module::Billing).await?,
        },
    ))
}

pub async fn store_recurring(user: Authenticated<User>, input: Valid<NewSchedule>) -> laravel::Result<Redirect> {
    let _ = recurring_api::store(user, input).await?;
    inertia::flash("toast", "Recurring invoice scheduled.")?;
    Ok(Redirect::back())
}

pub async fn update_recurring(
    user: Authenticated<User>,
    recurring_invoice: RecurringInvoice,
    input: Valid<EditSchedule>,
) -> laravel::Result<Redirect> {
    let _ = recurring_api::update(user, recurring_invoice, input).await?;
    inertia::flash("toast", "Schedule updated.")?;
    Ok(Redirect::back())
}

pub async fn projects(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let Json(projects) = projects_api::index(Authenticated(user.clone())).await?;
    Ok(inertia::render(
        "Sales/Projects/Index",
        props! {
            projects,
            clients => clients(&user).await?,
            units => units().await?,
            can => abilities(&user, Module::Billing).await?,
        },
    ))
}

pub async fn store_project(user: Authenticated<User>, input: Valid<NewProject>) -> laravel::Result<Redirect> {
    let (_, Json(project)) = projects_api::store(user, input).await?;
    inertia::flash("toast", format!("Project {} added.", project.name))?;
    Ok(Redirect::back())
}

pub async fn update_project(
    user: Authenticated<User>,
    project: Project,
    input: Valid<EditProject>,
) -> laravel::Result<Redirect> {
    let _ = projects_api::update(user, project, input).await?;
    inertia::flash("toast", "Project updated.")?;
    Ok(Redirect::back())
}
