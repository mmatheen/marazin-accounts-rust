use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::access::{self, UnitAccess};
use crate::actions::ledger;
use crate::models::{Action, BusinessUnit, Client, Module, Project, User};

#[laravel::input(fills = Project)]
#[validate(authenticated)]
pub struct NewProject {
    #[validate(required, exists(BusinessUnit::id))]
    business_unit_id: u64,
    #[validate(exists(Client::id))]
    client_id: Option<u64>,
    #[validate(required, max_length(255))]
    name: String,
}

#[laravel::input(fills = Project)]
#[validate(authenticated)]
pub struct EditProject {
    #[validate(required, max_length(255))]
    name: Sometimes<String>,
    #[validate(exists(Client::id))]
    client_id: Sometimes<Option<u64>>,
    is_active: Sometimes<bool>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<Project>>> {
    let units = access::units_for(&user, Module::Billing, Action::View).await?;
    laravel::abort_if(units.is_empty(), 403)?;

    let mut query = Project::query().order_by(Project::name);
    if let UnitAccess::Only(ids) = units {
        query = query.filter(Project::business_unit_id.is_in(ids));
    }

    Ok(Json(query.get().await?))
}

/// Every project gets its own cost centre, so its income and costs can be reported on.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewProject>,
) -> laravel::Result<(StatusCode, Json<Project>)> {
    access::authorize(&user, Module::Billing, Action::Create, Some(input.business_unit_id)).await?;

    let project = laravel::db::transaction(async |_| {
        let mut project = create!(Project { ..&input }).await?;
        let centre = ledger::cost_centre_for(project.business_unit_id, "project", project.id, &project.name).await?;
        update!(project {
            cost_centre_id: Some(centre.id)
        })
        .await?;
        Ok(project)
    })
    .await?;

    Ok((StatusCode::CREATED, Json(project)))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut project: Project,
    Valid(input): Valid<EditProject>,
) -> laravel::Result<Json<Project>> {
    access::authorize(&user, Module::Billing, Action::Edit, Some(project.business_unit_id)).await?;

    update!(project { ..input }).await?;

    Ok(Json(project))
}
