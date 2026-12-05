use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Action, Module, Role, RolePermission};

/// Name, description, super admin flag, and granted permissions.
type StarterRole = (&'static str, &'static str, bool, Vec<(Module, Action)>);

/// The starter roles from spec section 3. Admins can edit them after go-live.
#[seeder]
pub async fn roles() -> laravel::Result<()> {
    use Action::*;
    use Module::*;

    let everything: Vec<(Module, Action)> = Module::ALL
        .iter()
        .flat_map(|module| Action::ALL.map(|action| (*module, action)))
        .collect();
    let read_only: Vec<(Module, Action)> = Module::ALL
        .iter()
        .flat_map(|module| [(*module, View), (*module, Export), (*module, Print)])
        .collect();
    let accounting = [Ledger, Banking, Purchases, Billing, Academy, Investors, Reports];

    let starters: Vec<StarterRole> = vec![
        (
            "Super admin",
            "Everything, including role and approval setup",
            true,
            vec![],
        ),
        (
            "Management",
            "All units, all reports, final approvals",
            false,
            everything.clone(),
        ),
        (
            "Head of Finance",
            "All accounting, approvals, period close, chart of accounts",
            false,
            accounting
                .iter()
                .chain([Payroll, Approvals, AuditLog].iter())
                .flat_map(|module| Action::ALL.map(|action| (*module, action)))
                .collect(),
        ),
        (
            "Accounts executive",
            "Day-to-day entry; no approvals; no chart of accounts changes",
            false,
            accounting
                .iter()
                .flat_map(|module| [View, Create, Edit, Export, Print].map(|action| (*module, action)))
                .collect(),
        ),
        (
            "Payroll officer",
            "Employees, attendance, payroll runs; no general ledger",
            false,
            [Employees, Attendance, Payroll]
                .iter()
                .flat_map(|module| [View, Create, Edit, Export, Print].map(|action| (*module, action)))
                .collect(),
        ),
        (
            "Admin / front desk",
            "Record onsite collections and cash handover only",
            false,
            vec![(Academy, View), (Academy, Create), (Banking, Create)],
        ),
        (
            "Sales manager",
            "Set agent targets; view own team's collections",
            false,
            vec![(Academy, View), (Academy, Edit), (Reports, View)],
        ),
        (
            "Investor",
            "Read-only reports for their funded scope",
            false,
            vec![(Reports, View), (Investors, View)],
        ),
        ("Auditor", "Read-only everything for a date range", false, read_only),
    ];

    for (name, description, is_super_admin, permissions) in starters {
        let role = Role::first_or_create(
            Role::name.eq(name),
            create!(Role {
                description,
                is_super_admin,
                ..
            }),
        )
        .await?;

        for (module, action) in permissions {
            RolePermission::first_or_create(
                RolePermission::role_id.eq(role.id)
                    & RolePermission::module.eq(module)
                    & RolePermission::action.eq(action),
                create!(RolePermission { .. }),
            )
            .await?;
        }
    }

    Ok(())
}
