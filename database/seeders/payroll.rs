use laravel::db::seeder;
use laravel::model::create;

use crate::actions::payroll::approval_chains::{self, Chain};
use crate::models::{Action, Module, Role, RolePermission, TransactionType};

/// The COO and CEO as approver roles, and the starting payroll run chain: Head of Finance alone. Admins change the
/// chain on the payroll approvals screen, for example adding the COO and CEO above an amount.
#[seeder]
pub async fn payroll() -> laravel::Result<()> {
    for (name, description) in [
        (
            "COO",
            "Approves payroll and other requests where an approval chain names the COO",
        ),
        ("CEO", "Final approver where an approval chain names the CEO"),
    ] {
        let role = Role::first_or_create(Role::name.eq(name), create!(Role { description, .. })).await?;
        for (module, action) in [
            (Module::Approvals, Action::View),
            (Module::Approvals, Action::Approve),
            (Module::Payroll, Action::View),
            (Module::Reports, Action::View),
        ] {
            RolePermission::first_or_create(
                RolePermission::role_id.eq(role.id)
                    & RolePermission::module.eq(module)
                    & RolePermission::action.eq(action),
                create!(RolePermission { .. }),
            )
            .await?;
        }
    }

    let current = approval_chains::chain(TransactionType::PayrollRun).await?;
    if current == Chain::default()
        && let Some(finance) = approval_chains::role_id("Head of Finance").await?
    {
        approval_chains::save(
            TransactionType::PayrollRun,
            &Chain {
                roles: vec![finance],
                ..Chain::default()
            },
        )
        .await?;
    }
    Ok(())
}
