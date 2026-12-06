use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;

use crate::access;
use crate::audit::{self, Entry};
use crate::models::{Action, Module, Role, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewRole {
    #[validate(required, max_length(255), unique(Role::name))]
    name: String,
    #[validate(max_length(1000))]
    description: Option<String>,
}

/// Adds a role with no permissions; tick its permissions in the matrix afterwards.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewRole>,
) -> laravel::Result<Redirect> {
    access::authorize(&user, Module::Roles, Action::Create, None).await?;

    let role = create!(Role {
        name: &input.name,
        description: input.description.as_deref(),
    })
    .await?;
    audit::record(Some(&user), Entry::new("role.created", "role", role.id).after(&role)).await?;
    inertia::flash("toast", format!("Role {} added.", role.name))?;

    Ok(Redirect::back())
}
