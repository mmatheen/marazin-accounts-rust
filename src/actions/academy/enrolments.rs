use laravel::db::{self, Json};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use super::numbering::{self, INVOICE};
use crate::audit::{self, Entry};
use crate::events::EnrolmentDropped;
use crate::models::User;
use crate::models::academy::{
    Batch, Course, Enrolment, EnrolmentStatus, Installment, InstallmentStatus, Invoice, InvoiceLine, PlanStep,
};

/// An enrolment with the batch and invoice its money is booked against.
pub struct Billing {
    pub enrolment: Enrolment,
    pub batch: Batch,
    pub invoice: Invoice,
}

impl Billing {
    pub async fn load(enrolment_id: u64) -> laravel::Result<Self> {
        let enrolment = Enrolment::find_or_fail(enrolment_id).await?;
        let batch = Batch::find_or_fail(enrolment.batch_id).await?;
        let invoice = Invoice::query()
            .filter(Invoice::enrolment_id.eq(enrolment.id))
            .first_or_fail()
            .await?;

        Ok(Self {
            enrolment,
            batch,
            invoice,
        })
    }

    pub async fn installments(&self) -> laravel::Result<Vec<Installment>> {
        Installment::query()
            .filter(Installment::invoice_id.eq(self.invoice.id))
            .order_by(Installment::sequence.asc())
            .get()
            .await
    }

    pub async fn open_installments(&self) -> laravel::Result<Vec<Installment>> {
        Installment::query()
            .filter(Installment::invoice_id.eq(self.invoice.id))
            .filter(Installment::is_open())
            .order_by(Installment::sequence.asc())
            .lock_for_update()
            .get()
            .await
    }
}

pub struct NewEnrolment {
    pub student_id: u64,
    pub batch_id: u64,
    pub sales_agent_id: Option<u64>,
    pub enrolled_on: Date,
    pub plan: Option<Vec<PlanStep>>,
    pub transferred_from_id: Option<u64>,
}

/// Enrols a student and bills the full course fee on one invoice, with the course's instalment
/// plan or a plan agreed with this student (spec 5.1, 5.2).
pub async fn enrol(user: &User, new: NewEnrolment) -> laravel::Result<Billing> {
    let batch = Batch::find_or_fail(new.batch_id).await?;
    let course = Course::find_or_fail(batch.course_id).await?;

    let mut plan = new.plan.clone().unwrap_or_else(|| course.default_plan.0.clone());
    plan.sort_by_key(|step| step.months_after_start);

    let total = course.fee_total();

    if plan.is_empty() || plan.iter().map(|step| step.amount_cents).sum::<i64>() != total {
        invalid!(plan => format!("The instalments must add up to the course fee of {}.", super::lkr(total)));
    }

    let already_enrolled = Enrolment::query()
        .filter(Enrolment::student_id.eq(new.student_id))
        .filter(Enrolment::batch_id.eq(batch.id))
        .filter(Enrolment::status.eq(EnrolmentStatus::Active))
        .exists()
        .await?;

    if already_enrolled {
        invalid!(batch_id => "The student is already enrolled in this batch.");
    }

    let unit = super::unit().await?;

    db::transaction(async |_| {
        let enrolment = create!(Enrolment {
            student_id: new.student_id,
            batch_id: batch.id,
            sales_agent_id: new.sales_agent_id,
            enrolled_on: new.enrolled_on,
            transferred_from_id: new.transferred_from_id,
        })
        .await?;

        let lines: Vec<InvoiceLine> = course
            .fees
            .iter()
            .map(|fee| InvoiceLine {
                kind: fee.kind,
                label: fee.label.clone(),
                amount_cents: fee.amount_cents,
                pass_through: fee.pass_through,
            })
            .collect();
        let pass_through: i64 = lines
            .iter()
            .filter(|line| line.pass_through)
            .map(|line| line.amount_cents)
            .sum();

        let invoice = create!(Invoice {
            enrolment_id: enrolment.id,
            number: numbering::next(INVOICE).await?,
            issued_on: new.enrolled_on,
            lines: Json(lines),
            gross_cents: total,
            pass_through_cents: pass_through,
            revenue_cents: total - pass_through,
        })
        .await?;

        for (index, step) in plan.iter().enumerate() {
            let due_on = batch
                .starts_on
                .checked_add(i64::from(step.months_after_start).months())?
                .max(new.enrolled_on);

            create!(Installment {
                invoice_id: invoice.id,
                sequence: index as i32 + 1,
                due_on,
                amount_cents: step.amount_cents,
            })
            .await?;
        }

        audit::record(
            Some(user),
            Entry::new("academy.enrolment.created", "academy_enrolment", enrolment.id)
                .unit(unit.id)
                .after(&invoice),
        )
        .await?;

        Ok(Billing {
            enrolment,
            batch: batch.clone(),
            invoice,
        })
    })
    .await
}

/// Marks a student dropped. What they still owe stays on their account as "uncollectable
/// outstanding": instalments not yet due never reach the ledger (spec 5.2, open decision 1).
pub async fn drop_out(user: &User, enrolment: Enrolment, on: Date, reason: String) -> laravel::Result<Enrolment> {
    if !enrolment.is_active() {
        invalid!(enrolment => "Only an active enrolment can be dropped.");
    }

    let unit = super::unit().await?;
    let billing = Billing::load(enrolment.id).await?;

    db::transaction(async |_| {
        let mut enrolment = billing.enrolment.clone();
        let before = enrolment.clone();

        let open = billing.open_installments().await?;
        let uncollectable: i64 = open.iter().map(Installment::open_cents).sum();

        update!(Installment::query()
            .filter(Installment::invoice_id.eq(billing.invoice.id))
            .filter(Installment::status.eq(InstallmentStatus::Scheduled)) {
            status: InstallmentStatus::Uncollectable,
        })
        .await?;

        update!(enrolment {
            status: EnrolmentStatus::Dropped,
            dropped_on: on,
            drop_reason: &reason,
            uncollectable_cents: uncollectable,
        })
        .await?;

        audit::record(
            Some(user),
            Entry::new("academy.enrolment.dropped", "academy_enrolment", enrolment.id)
                .unit(unit.id)
                .before(&before)
                .after(&enrolment),
        )
        .await?;

        EnrolmentDropped {
            enrolment_id: enrolment.id,
            uncollectable_cents: uncollectable,
        }
        .dispatch()
        .await?;

        Ok(enrolment)
    })
    .await
}
