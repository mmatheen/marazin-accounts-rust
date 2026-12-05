use laravel::http::Created;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::access;
use crate::actions::payroll::approvals;
use crate::audit::{self, Entry};
use crate::models::payroll::{ComponentKind, Employment, PayLine, SalaryComponent, SalaryRevision, Variability};
use crate::models::{Action, Module, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewSalaryRevision {
    #[validate(required)]
    pub effective_from: Date,
    #[validate(required, min_items(1), max_items(30))]
    pub lines: Vec<PayLine>,
    #[validate(required, max_length(2000))]
    pub reason: String,
}

/// The employment's salary history, newest first (spec 4.2).
pub async fn index(
    Authenticated(user): Authenticated<User>,
    employment: Employment,
) -> laravel::Result<Json<Vec<SalaryRevision>>> {
    access::authorize(&user, Module::Payroll, Action::View, Some(employment.business_unit_id)).await?;
    Ok(Json(
        SalaryRevision::query()
            .filter(SalaryRevision::employment_id.eq(employment.id))
            .order_by(SalaryRevision::effective_from.desc())
            .order_by(SalaryRevision::id.desc())
            .get()
            .await?,
    ))
}

/// A new salary structure from a date. It is paid only once the approval engine approves it.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    employment: Employment,
    Valid(input): Valid<NewSalaryRevision>,
) -> laravel::Result<Created<SalaryRevision>> {
    access::authorize(
        &user,
        Module::Payroll,
        Action::Create,
        Some(employment.business_unit_id),
    )
    .await?;

    let components = SalaryComponent::query()
        .filter(SalaryComponent::is_active.eq(true))
        .get()
        .await?;
    for (index, line) in input.lines.iter().enumerate() {
        match components.iter().find(|c| c.code == line.component) {
            Some(c) if c.kind == ComponentKind::Earning && c.variability == Variability::Fixed => {}
            Some(_) => {
                invalid!(format!("lines.{index}.component") => "Only fixed earnings belong in a salary structure; enter variable pay on the run.")
            }
            None => invalid!(format!("lines.{index}.component") => "This salary component does not exist."),
        }
    }

    let revision = laravel::db::transaction(async |_| {
        let revision = create!(SalaryRevision {
            employment_id: employment.id,
            effective_from: input.effective_from,
            lines: laravel::db::Json(input.lines.clone()),
            reason: &input.reason,
            requested_by: user.id,
        })
        .await?;
        audit::record(
            Some(&user),
            Entry::new("salary.change_requested", "salary_revision", revision.id)
                .unit(employment.business_unit_id)
                .after(&revision),
        )
        .await?;
        approvals::submit_salary_revision(&revision, &user).await?;
        Ok(revision)
    })
    .await?;

    Ok(Created(SalaryRevision::find_or_fail(revision.id).await?))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    salary_revision: SalaryRevision,
) -> laravel::Result<Json<SalaryRevision>> {
    let employment = Employment::find_or_fail(salary_revision.employment_id).await?;
    access::authorize(&user, Module::Payroll, Action::View, Some(employment.business_unit_id)).await?;
    Ok(Json(salary_revision))
}
