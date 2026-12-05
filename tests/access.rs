use app::access::{self, UnitAccess};
use app::models::{Action, BusinessUnit, Module, Role, RoleAssignment, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn unit(code: &str) -> BusinessUnit {
    BusinessUnit::first_where(BusinessUnit::code.eq(code))
        .await
        .unwrap()
        .unwrap()
}

async fn role(name: &str) -> Role {
    Role::first_where(Role::name.eq(name)).await.unwrap().unwrap()
}

#[laravel::test]
async fn a_role_in_one_unit_does_not_reach_the_other(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (academy, software) = (unit("MA").await, unit("SW").await);

    create!(RoleAssignment {
        user_id: user.id,
        role_id: role("Payroll officer").await.id,
        business_unit_id: academy.id,
    })
    .await?;

    assert!(access::allows(&user, Module::Payroll, Action::Create, Some(academy.id)).await?);
    assert!(!access::allows(&user, Module::Payroll, Action::Create, Some(software.id)).await?);
    assert!(!access::allows(&user, Module::Payroll, Action::Approve, Some(academy.id)).await?);
    assert!(!access::allows(&user, Module::Ledger, Action::View, Some(academy.id)).await?);
    assert!(!access::allows(&user, Module::Payroll, Action::View, None).await?);

    assert_eq!(
        access::units_for(&user, Module::Payroll, Action::View).await?,
        UnitAccess::Only(vec![academy.id])
    );

    Ok(())
}

#[laravel::test]
async fn a_company_wide_role_covers_every_unit(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    create!(RoleAssignment {
        user_id: user.id,
        role_id: role("Management").await.id
    })
    .await?;

    assert!(access::allows(&user, Module::Ledger, Action::Approve, Some(unit("SW").await.id)).await?);
    assert!(access::allows(&user, Module::Reports, Action::View, None).await?);
    assert_eq!(
        access::units_for(&user, Module::Reports, Action::View).await?,
        UnitAccess::All
    );

    Ok(())
}

#[laravel::test]
async fn super_admins_may_do_anything(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    create!(RoleAssignment {
        user_id: user.id,
        role_id: role("Super admin").await.id
    })
    .await?;

    assert!(access::allows(&user, Module::Roles, Action::Delete, None).await?);

    Ok(())
}

#[laravel::test]
async fn users_without_roles_may_do_nothing(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    assert!(!access::allows(&user, Module::Reports, Action::View, Some(unit("MA").await.id)).await?);
    assert!(
        access::units_for(&user, Module::Reports, Action::View)
            .await?
            .is_empty()
    );

    Ok(())
}
