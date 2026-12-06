use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;

use crate::access;
use crate::audit::{self, Entry};
use crate::models::{Action, BusinessUnit, Module, Role, RoleAssignment, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewAssignment {
    #[validate(required, exists(Role::id))]
    role_id: u64,
    #[validate(exists(BusinessUnit::id))]
    business_unit_id: Option<u64>,
}

/// Gives `person` a role, in one business unit or (without a unit) in every unit.
pub async fn store(
    Authenticated(admin): Authenticated<User>,
    person: User,
    Valid(input): Valid<NewAssignment>,
) -> laravel::Result<Redirect> {
    access::authorize(&admin, Module::Users, Action::Edit, None).await?;

    let assignment = create!(RoleAssignment {
        user_id: person.id,
        role_id: input.role_id,
        business_unit_id: input.business_unit_id,
    })
    .await?;
    audit::record(
        Some(&admin),
        Entry::new("role_assignment.created", "role_assignment", assignment.id)
            .unit(assignment.business_unit_id)
            .after(&assignment),
    )
    .await?;
    inertia::flash("toast", format!("Role added for {}.", person.name))?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    role_assignment: RoleAssignment,
) -> laravel::Result<Redirect> {
    access::authorize(&user, Module::Users, Action::Edit, None).await?;
    if role_assignment.user_id == user.id {
        laravel::abort!(403, "You can't remove your own roles; ask another administrator.");
    }

    let removed = role_assignment.clone();
    role_assignment.delete().await?;
    audit::record(
        Some(&user),
        Entry::new("role_assignment.deleted", "role_assignment", removed.id)
            .unit(removed.business_unit_id)
            .before(&removed),
    )
    .await?;
    inertia::flash("toast", "Role removed.")?;

    Ok(Redirect::back())
}
