use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use serde::Serialize;

use crate::access;
use crate::audit::{self, Entry};
use crate::models::{Action, BusinessUnit, Module, Role, RoleAssignment, RolePermission, User};

#[derive(Serialize)]
struct UserRow {
    id: u64,
    name: String,
    email: String,
    assignments: Vec<RoleAssignment>,
}

#[derive(Serialize)]
struct RoleRow {
    #[serde(flatten)]
    role: Role,
    permissions: Vec<RolePermission>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    access::authorize(&user, Module::Users, Action::View, None).await?;

    let assignments = RoleAssignment::query().order_by(RoleAssignment::id.asc()).get().await?;
    let users: Vec<UserRow> = User::query()
        .order_by(User::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|person| UserRow {
            assignments: assignments
                .iter()
                .filter(|assignment| assignment.user_id == person.id)
                .cloned()
                .collect(),
            id: person.id,
            name: person.name,
            email: person.email,
        })
        .collect();

    let permissions = RolePermission::query().get().await?;
    let roles: Vec<RoleRow> = Role::query()
        .order_by(Role::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|role| RoleRow {
            permissions: permissions
                .iter()
                .filter(|permission| permission.role_id == role.id)
                .cloned()
                .collect(),
            role,
        })
        .collect();

    let units = BusinessUnit::query().order_by(BusinessUnit::id.asc()).get().await?;

    Ok(inertia::render(
        "Admin/Users/Index",
        props! {
            users,
            roles,
            units => units.into_iter().map(|unit| serde_json::json!({ "id": unit.id, "code": unit.code, "name": unit.name })).collect::<Vec<_>>(),
            modules => Module::ALL,
            actions => Action::ALL,
            can => serde_json::json!({
                "create_users": access::allows(&user, Module::Users, Action::Create, None).await?,
                "edit_users": access::allows(&user, Module::Users, Action::Edit, None).await?,
                "create_roles": access::allows(&user, Module::Roles, Action::Create, None).await?,
                "edit_roles": access::allows(&user, Module::Roles, Action::Edit, None).await?,
            }),
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,
    #[validate(required, password)]
    password: Password,
    #[validate(required, exists(Role::id))]
    role_id: u64,
    #[validate(exists(BusinessUnit::id))]
    business_unit_id: Option<u64>,
}

/// Adds a person who can sign in, with their first role. Share the password with them privately.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewUser>,
) -> laravel::Result<Redirect> {
    access::authorize(&user, Module::Users, Action::Create, None).await?;

    let created = create!(User {
        name: &input.name,
        email: &input.email,
        email_verified_at: laravel::now(),
        password: &input.password,
    })
    .await?;
    create!(RoleAssignment {
        user_id: created.id,
        role_id: input.role_id,
        business_unit_id: input.business_unit_id,
    })
    .await?;

    audit::record(
        Some(&user),
        Entry::new("user.created", "user", created.id).after(&created),
    )
    .await?;
    inertia::flash("toast", format!("{} can now sign in.", created.name))?;

    Ok(Redirect::back())
}
