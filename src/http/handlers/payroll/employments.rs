use laravel::http::Created;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::Sometimes;

use crate::access;
use crate::audit::{self, Entry};
use crate::models::payroll::{Employee, Employment, LateRule, OtRule};
use crate::models::{Action, BusinessUnit, Module, User};

#[laravel::input(fills = Employment)]
#[validate(authenticated)]
pub struct NewEmployment {
    #[validate(required, exists(BusinessUnit::id))]
    pub business_unit_id: u64,
    #[validate(required, max_length(255))]
    pub designation: String,
    pub department: Option<String>,
    pub location: Option<String>,
    #[validate(required)]
    pub starts_on: Date,
    pub ends_on: Option<Date>,
    /// A fixed day count such as `30`, or `working_days`.
    pub no_pay_divisor: Sometimes<String>,
    pub late_rule: Sometimes<LateRule>,
    #[validate(min_value(0))]
    pub late_rate: Option<Decimal>,
    pub ot_rule: Sometimes<OtRule>,
    #[validate(min_value(0))]
    pub ot_rate: Option<Decimal>,
    #[validate(min_value(1), max_value(24))]
    pub hours_per_day: Sometimes<Decimal>,
}

#[laravel::input(fills = Employment)]
#[validate(authenticated)]
pub struct EditEmployment {
    #[validate(required, max_length(255))]
    pub designation: Sometimes<String>,
    pub department: Sometimes<Option<String>>,
    pub location: Sometimes<Option<String>>,
    pub ends_on: Sometimes<Option<Date>>,
    pub no_pay_divisor: Sometimes<String>,
    pub late_rule: Sometimes<LateRule>,
    pub late_rate: Sometimes<Option<Decimal>>,
    pub ot_rule: Sometimes<OtRule>,
    pub ot_rate: Sometimes<Option<Decimal>>,
    pub hours_per_day: Sometimes<Decimal>,
}

/// Gives a person an employment in a unit. Someone paid by both units has one employment in each (spec 4.1).
pub async fn store(
    Authenticated(user): Authenticated<User>,
    employee: Employee,
    Valid(input): Valid<NewEmployment>,
) -> laravel::Result<Created<Employment>> {
    access::authorize(&user, Module::Employees, Action::Create, Some(input.business_unit_id)).await?;
    validate_divisor(&input.no_pay_divisor)?;

    let employment = laravel::db::transaction(async |_| {
        let employment = create!(Employment {
            employee: &employee,
            ..input
        })
        .await?;
        audit::record(
            Some(&user),
            Entry::new("employment.created", "employment", employment.id)
                .unit(employment.business_unit_id)
                .after(&employment),
        )
        .await?;
        Ok(employment)
    })
    .await?;

    Ok(Created(employment))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut employment: Employment,
    Valid(input): Valid<EditEmployment>,
) -> laravel::Result<Json<Employment>> {
    access::authorize(
        &user,
        Module::Employees,
        Action::Edit,
        Some(employment.business_unit_id),
    )
    .await?;
    validate_divisor(&input.no_pay_divisor)?;

    laravel::db::transaction(async |_| {
        let before = employment.clone();
        update!(employment { ..input }).await?;
        audit::record(
            Some(&user),
            Entry::new("employment.updated", "employment", employment.id)
                .unit(employment.business_unit_id)
                .before(&before)
                .after(&employment),
        )
        .await?;
        Ok(())
    })
    .await?;

    Ok(Json(employment))
}

fn validate_divisor(divisor: &Sometimes<String>) -> laravel::Result<()> {
    if let Some(divisor) = divisor.present()
        && divisor != "working_days"
        && divisor.parse::<u32>().is_err()
    {
        laravel::validation::invalid!(no_pay_divisor => "Use a number of days such as 30, or working_days.");
    }
    Ok(())
}
