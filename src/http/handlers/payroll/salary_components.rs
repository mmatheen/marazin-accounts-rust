use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;

use super::authorize_any;
use crate::audit::{self, Entry};
use crate::models::payroll::{ComponentKind, SalaryComponent, Variability};
use crate::models::{Action, Module, User};

#[laravel::input(fills = SalaryComponent)]
#[validate(authenticated)]
pub struct NewComponent {
    #[transform(uppercase)]
    #[validate(required, max_length(32), alpha_dash, unique(SalaryComponent::code))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    pub kind: ComponentKind,
    #[serde(default)]
    pub epf_etf_liable: bool,
    #[serde(default)]
    pub apit_taxable: bool,
    pub variability: Variability,
    #[serde(default)]
    pub prorated_by_attendance: bool,
    #[serde(default)]
    pub in_rate_base: bool,
    pub regular: Sometimes<bool>,
}

/// Flags change how a component is taxed from the next calculation; already locked runs keep their figures.
#[laravel::input(fills = SalaryComponent)]
#[validate(authenticated)]
pub struct EditComponent {
    #[validate(required, max_length(255))]
    pub name: Sometimes<String>,
    pub epf_etf_liable: Sometimes<bool>,
    pub apit_taxable: Sometimes<bool>,
    pub prorated_by_attendance: Sometimes<bool>,
    pub in_rate_base: Sometimes<bool>,
    pub regular: Sometimes<bool>,
    pub is_active: Sometimes<bool>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<SalaryComponent>>> {
    authorize_any(&user, Module::Payroll, Action::View).await?;
    Ok(Json(
        SalaryComponent::query()
            .order_by(SalaryComponent::id.asc())
            .get()
            .await?,
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewComponent>,
) -> laravel::Result<Created<SalaryComponent>> {
    authorize_any(&user, Module::Settings, Action::Edit).await?;
    let component = laravel::db::transaction(async |_| {
        let component = create!(SalaryComponent { ..input }).await?;
        audit::record(
            Some(&user),
            Entry::new("salary_component.created", "salary_component", component.id).after(&component),
        )
        .await?;
        Ok(component)
    })
    .await?;
    Ok(Created(component))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut salary_component: SalaryComponent,
    Valid(input): Valid<EditComponent>,
) -> laravel::Result<Json<SalaryComponent>> {
    authorize_any(&user, Module::Settings, Action::Edit).await?;
    laravel::db::transaction(async |_| {
        let before = salary_component.clone();
        update!(salary_component { ..input }).await?;
        audit::record(
            Some(&user),
            Entry::new("salary_component.updated", "salary_component", salary_component.id)
                .before(&before)
                .after(&salary_component),
        )
        .await?;
        Ok(())
    })
    .await?;
    Ok(Json(salary_component))
}
