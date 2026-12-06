use laravel::http::Created;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{Sometimes, invalid};

use crate::access;
use crate::actions::payroll::approvals;
use crate::audit::{self, Entry};
use crate::config::payroll::Payroll;
use crate::models::payroll::{ApprovalStatus, Employee, Employment, LoanKind, SalaryRevision, StaffLoan};
use crate::models::{Action, BusinessUnit, Module, User};

#[laravel::query]
#[derive(Default)]
pub struct LoanFilters {
    pub employee_id: Option<u64>,
    #[serde(default)]
    pub open: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewLoan {
    #[validate(required, exists(Employee::id))]
    pub employee_id: u64,
    #[validate(required, exists(BusinessUnit::id))]
    pub business_unit_id: u64,
    pub kind: LoanKind,
    #[validate(required, min_value(1))]
    pub amount: Decimal,
    /// Monthly instalment for a loan; an advance is recovered in full, so this is ignored for one.
    #[validate(min_value(1))]
    pub instalment: Option<Decimal>,
    /// The first payroll month that recovers it.
    #[validate(required)]
    pub recover_from: Date,
    #[validate(required, max_length(2000))]
    pub reason: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct EditLoan {
    /// Early settlement: the next run recovers the whole balance.
    pub settle_in_full: Sometimes<bool>,
    pub paid_out_on: Sometimes<Option<Date>>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<LoanFilters>,
) -> laravel::Result<Json<Vec<StaffLoan>>> {
    let units = super::authorize_any(&user, Module::Payroll, Action::View).await?;
    let mut loans = StaffLoan::query().order_by(StaffLoan::id.desc());
    if let Some(employee) = filters.employee_id {
        loans = loans.filter(StaffLoan::employee_id.eq(employee));
    }
    let zero = Decimal::from(0);
    Ok(Json(
        loans
            .get()
            .await?
            .into_iter()
            .filter(|l| units.includes(l.business_unit_id))
            .filter(|l| !filters.open || (l.status != ApprovalStatus::Rejected && l.balance > zero))
            .collect(),
    ))
}

/// A salary advance or staff loan, sent for approval before payout (spec 4.4).
///
/// Decision 5 (agreed 2026-12-06): loans are interest free and capped; the cap figures are guesses kept in config.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewLoan>,
) -> laravel::Result<Created<StaffLoan>> {
    access::authorize(&user, Module::Payroll, Action::Create, Some(input.business_unit_id)).await?;

    let Some(employment) = Employment::query()
        .filter(Employment::employee_id.eq(input.employee_id))
        .filter(Employment::business_unit_id.eq(input.business_unit_id))
        .first()
        .await?
    else {
        invalid!(business_unit_id => "The employee has no employment in this unit to recover it from.");
    };
    let instalment = match (input.kind, &input.instalment) {
        (LoanKind::Advance, _) => input.amount.clone(),
        (LoanKind::Loan, Some(instalment)) if *instalment <= input.amount => instalment.clone(),
        (LoanKind::Loan, Some(_)) => invalid!(instalment => "The instalment can't be more than the loan."),
        (LoanKind::Loan, None) => invalid!(instalment => "A loan needs a monthly instalment."),
    };
    if input.kind == LoanKind::Loan {
        check_loan_caps(&input, &instalment, &employment).await?;
    }

    let loan = laravel::db::transaction(async |_| {
        let loan = create!(StaffLoan {
            employee_id: input.employee_id,
            business_unit_id: input.business_unit_id,
            kind: input.kind,
            amount: &input.amount,
            instalment,
            balance: &input.amount,
            recover_from: input.recover_from.first_of_month(),
            reason: &input.reason,
            requested_by: user.id,
        })
        .await?;
        audit::record(
            Some(&user),
            Entry::new("loan.requested", "staff_loan", loan.id)
                .unit(loan.business_unit_id)
                .after(&loan),
        )
        .await?;
        approvals::submit_staff_loan(&loan, &user).await?;
        Ok(loan)
    })
    .await?;

    Ok(Created(StaffLoan::find_or_fail(loan.id).await?))
}

async fn check_loan_caps(input: &NewLoan, instalment: &Decimal, employment: &Employment) -> laravel::Result<()> {
    let caps = Payroll::current();
    let repaying = StaffLoan::query()
        .filter(StaffLoan::employee_id.eq(input.employee_id))
        .filter(StaffLoan::kind.eq(LoanKind::Loan))
        .filter(StaffLoan::status.ne(ApprovalStatus::Rejected))
        .filter(StaffLoan::balance.gt(Decimal::from(0)))
        .exists()
        .await?;
    if repaying {
        invalid!(employee_id => "The employee is still repaying a loan; a new one can follow once it is cleared.");
    }

    let most = caps.loan_max_instalments;
    if input.amount > instalment.clone() * Decimal::from(most) {
        invalid!(instalment => format!("The loan must be repaid within {most} monthly instalments."));
    }

    let basic: Decimal = SalaryRevision::in_force(employment.id, input.recover_from)
        .await?
        .map(|revision| {
            revision
                .lines
                .0
                .iter()
                .filter(|line| line.component == "BASIC")
                .fold(Decimal::from(0), |sum, line| sum + line.amount.clone())
        })
        .unwrap_or_else(|| Decimal::from(0));
    let multiple = caps.loan_max_basic_multiple;
    if input.amount > basic * Decimal::from(multiple) {
        invalid!(amount => format!("A loan can be at most {multiple} times the monthly basic salary."));
    }
    Ok(())
}

pub async fn show(Authenticated(user): Authenticated<User>, staff_loan: StaffLoan) -> laravel::Result<Json<StaffLoan>> {
    access::authorize(&user, Module::Payroll, Action::View, Some(staff_loan.business_unit_id)).await?;
    Ok(Json(staff_loan))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut staff_loan: StaffLoan,
    Valid(input): Valid<EditLoan>,
) -> laravel::Result<Json<StaffLoan>> {
    access::authorize(&user, Module::Payroll, Action::Edit, Some(staff_loan.business_unit_id)).await?;
    if staff_loan.status != ApprovalStatus::Approved {
        return Err(laravel::abort_with(
            409,
            "Only an approved loan can be paid out or settled early.",
        ));
    }

    laravel::db::transaction(async |_| {
        let before = staff_loan.clone();
        let mut change = staff_loan.update();
        if let Some(settle) = input.settle_in_full.present() {
            change = change.settle_in_full(*settle);
        }
        if let Some(paid_out_on) = input.paid_out_on.present() {
            change = change.paid_out_on(*paid_out_on);
        }
        change.await?;
        audit::record(
            Some(&user),
            Entry::new("loan.updated", "staff_loan", staff_loan.id)
                .unit(staff_loan.business_unit_id)
                .before(&before)
                .after(&staff_loan),
        )
        .await?;
        Ok(())
    })
    .await?;

    Ok(Json(staff_loan))
}
