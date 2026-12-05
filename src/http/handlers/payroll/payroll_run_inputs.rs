use laravel::http::NoContent;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::access;
use crate::models::payroll::{Employee, PayrollRun, PayrollRunInput, SalaryComponent, Variability};
use crate::models::{Action, Module, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewInput {
    #[validate(required, exists(Employee::id))]
    pub employee_id: u64,
    #[validate(required, exists(SalaryComponent::code))]
    pub component_code: String,
    #[validate(required, min_value(0))]
    pub amount: Decimal,
    #[validate(max_length(500))]
    pub note: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    payroll_run: PayrollRun,
) -> laravel::Result<Json<Vec<PayrollRunInput>>> {
    access::authorize(&user, Module::Payroll, Action::View, Some(payroll_run.business_unit_id)).await?;
    Ok(Json(
        PayrollRunInput::query()
            .filter(PayrollRunInput::payroll_run_id.eq(payroll_run.id))
            .order_by(PayrollRunInput::id.asc())
            .get()
            .await?,
    ))
}

/// Sets one employee's variable pay for the run (commission, incentive, bonus, arrears, a mentor payout, or a
/// one-off deduction), replacing any earlier amount for that component. The run must be recalculated afterwards.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    payroll_run: PayrollRun,
    Valid(input): Valid<NewInput>,
) -> laravel::Result<Json<PayrollRunInput>> {
    access::authorize(&user, Module::Payroll, Action::Edit, Some(payroll_run.business_unit_id)).await?;
    if !payroll_run.is_editable() {
        return Err(laravel::abort_with(
            409,
            "Inputs can only change while the run is a draft or rejected.",
        ));
    }
    let component = SalaryComponent::first_where(SalaryComponent::code.eq(&input.component_code))
        .await?
        .ok_or_else(|| laravel::abort(422))?;
    if component.variability != Variability::Variable {
        invalid!(component_code => "Fixed pay comes from the salary structure; use a variable component here.");
    }

    let row = PayrollRunInput::update_or_create(
        PayrollRunInput::payroll_run_id.eq(payroll_run.id)
            & PayrollRunInput::employee_id.eq(input.employee_id)
            & PayrollRunInput::component_code.eq(&input.component_code),
        create!(PayrollRunInput {
            amount: &input.amount,
            note: input.note.clone(),
            ..
        }),
    )
    .await?;

    Ok(Json(row))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    payroll_run: PayrollRun,
    Params((_, input_id)): Params<(u64, u64)>,
) -> laravel::Result<NoContent> {
    access::authorize(&user, Module::Payroll, Action::Edit, Some(payroll_run.business_unit_id)).await?;
    if !payroll_run.is_editable() {
        return Err(laravel::abort_with(
            409,
            "Inputs can only change while the run is a draft or rejected.",
        ));
    }
    PayrollRunInput::query()
        .filter(PayrollRunInput::payroll_run_id.eq(payroll_run.id))
        .filter(PayrollRunInput::id.eq(input_id))
        .delete()
        .await?;
    Ok(NoContent)
}
