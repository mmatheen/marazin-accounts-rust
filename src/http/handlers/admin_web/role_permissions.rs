use laravel::db;
use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;
use serde::Serialize;

use crate::access;
use crate::audit::{self, Entry};
use crate::models::{Action, Module, Role, RolePermission, User};

#[laravel::input]
#[derive(Serialize)]
pub struct Grant {
    module: Module,
    action: Action,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PermissionSet {
    #[serde(default)]
    permissions: Vec<Grant>,
}

/// Replaces everything `role` may do with the ticked boxes of the permission matrix.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    role: Role,
    Valid(input): Valid<PermissionSet>,
) -> laravel::Result<Redirect> {
    access::authorize(&user, Module::Roles, Action::Edit, None).await?;
    if role.is_super_admin {
        laravel::abort!(403, "The super admin role can do everything and can't be narrowed.");
    }

    let before: Vec<(Module, Action)> = RolePermission::query()
        .filter(RolePermission::role_id.eq(role.id))
        .get()
        .await?
        .into_iter()
        .map(|permission| (permission.module, permission.action))
        .collect();

    db::transaction(async |_| {
        RolePermission::query()
            .filter(RolePermission::role_id.eq(role.id))
            .delete()
            .await?;
        for grant in &input.permissions {
            create!(RolePermission {
                role_id: role.id,
                module: grant.module,
                action: grant.action,
            })
            .await?;
        }
        laravel::Result::Ok(())
    })
    .await?;

    audit::record(
        Some(&user),
        Entry::new("role.permissions_updated", "role", role.id)
            .before(&before)
            .after(&input.permissions),
    )
    .await?;
    inertia::flash("toast", format!("Permissions saved for {}.", role.name))?;

    Ok(Redirect::back())
}
