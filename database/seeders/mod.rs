mod organisation;
mod payroll;
mod roles;

use laravel::db::seeder;
use laravel::model::create;

pub use organisation::organisation;
pub use payroll::payroll;
pub use roles::roles;

use crate::models::{Role, RoleAssignment, User};

/// Units, locations and starter roles: rows every environment needs, tests included.
#[seeder(without_events)]
pub async fn reference_data() -> laravel::Result<()> {
    organisation().await?;
    roles().await?;
    payroll().await
}

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    reference_data().await?;

    let admin = User::first_or_create(
        User::email.eq("admin@example.com"),
        create!(User {
            name: "Super Admin",
            password: "password",
            ..
        }),
    )
    .await?;

    let super_admin = Role::first_where(Role::name.eq("Super admin"))
        .await?
        .expect("seeded above");

    RoleAssignment::first_or_create(
        RoleAssignment::user_id.eq(admin.id)
            & RoleAssignment::role_id.eq(super_admin.id)
            & RoleAssignment::business_unit_id.is_null(),
        create!(RoleAssignment { .. }),
    )
    .await?;

    Ok(())
}
