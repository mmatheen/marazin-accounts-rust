//! Role-based permissions, checked per module, per action and per business unit (spec section 3).

use crate::models::{Action, Module, Role, RoleAssignment, RolePermission, User};

/// Which business units a user may act in for a given module and action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnitAccess {
    All,
    Only(Vec<u64>),
}

impl UnitAccess {
    pub fn includes(&self, unit: u64) -> bool {
        match self {
            UnitAccess::All => true,
            UnitAccess::Only(units) => units.contains(&unit),
        }
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, UnitAccess::Only(units) if units.is_empty())
    }
}

/// Whether `user` may perform `action` on `module` in `unit`. Pass `None` for company-wide work,
/// such as consolidated reports or role setup, which needs a role granted across every unit.
pub async fn allows(user: &User, module: Module, action: Action, unit: Option<u64>) -> laravel::Result<bool> {
    let assignments = assignments_covering(user.id, unit).await?;

    granted_by_any(&assignments, module, action).await
}

/// Responds `403` unless `user` may perform `action` on `module` in `unit`.
pub async fn authorize(user: &User, module: Module, action: Action, unit: Option<u64>) -> laravel::Result<()> {
    laravel::abort_unless(allows(user, module, action, unit).await?, 403)
}

/// The units in which `user` may perform `action` on `module`, for filtering lists and reports.
pub async fn units_for(user: &User, module: Module, action: Action) -> laravel::Result<UnitAccess> {
    let assignments = RoleAssignment::query()
        .filter(RoleAssignment::user_id.eq(user.id))
        .get()
        .await?;

    let company_wide: Vec<_> = assignments
        .iter()
        .filter(|assignment| assignment.business_unit_id.is_none())
        .cloned()
        .collect();

    if granted_by_any(&company_wide, module, action).await? {
        return Ok(UnitAccess::All);
    }

    let mut units = Vec::new();

    for assignment in &assignments {
        if let Some(unit) = assignment.business_unit_id
            && !units.contains(&unit)
            && granted_by_any(std::slice::from_ref(assignment), module, action).await?
        {
            units.push(unit);
        }
    }

    Ok(UnitAccess::Only(units))
}

/// Whether `user` holds `role_id` in `unit`, either through a unit assignment or a company-wide one.
pub async fn holds_role(user_id: u64, role_id: u64, unit: u64) -> laravel::Result<bool> {
    RoleAssignment::query()
        .filter(RoleAssignment::user_id.eq(user_id))
        .filter(RoleAssignment::role_id.eq(role_id))
        .filter(RoleAssignment::business_unit_id.is_null() | RoleAssignment::business_unit_id.eq(unit))
        .exists()
        .await
}

async fn assignments_covering(user_id: u64, unit: Option<u64>) -> laravel::Result<Vec<RoleAssignment>> {
    let query = RoleAssignment::query().filter(RoleAssignment::user_id.eq(user_id));

    let query = match unit {
        Some(unit) => {
            query.filter(RoleAssignment::business_unit_id.is_null() | RoleAssignment::business_unit_id.eq(unit))
        }
        None => query.filter(RoleAssignment::business_unit_id.is_null()),
    };

    query.get().await
}

async fn granted_by_any(assignments: &[RoleAssignment], module: Module, action: Action) -> laravel::Result<bool> {
    let role_ids: Vec<u64> = assignments.iter().map(|assignment| assignment.role_id).collect();

    if role_ids.is_empty() {
        return Ok(false);
    }

    let super_admin = Role::query()
        .filter(Role::id.is_in(&role_ids) & Role::is_super_admin.eq(true))
        .exists()
        .await?;

    if super_admin {
        return Ok(true);
    }

    RolePermission::query()
        .filter(RolePermission::role_id.is_in(&role_ids))
        .filter(RolePermission::module.eq(module))
        .filter(RolePermission::action.eq(action))
        .exists()
        .await
}

/// What `user` can reach anywhere in the company: their role names, the modules they can view in at
/// least one unit, and the units they can see. Drives the web app's navigation and unit switcher.
pub struct Workspace {
    pub roles: Vec<String>,
    pub modules: Vec<Module>,
    pub units: UnitAccess,
}

pub async fn workspace(user: &User) -> laravel::Result<Workspace> {
    let assignments = RoleAssignment::query()
        .filter(RoleAssignment::user_id.eq(user.id))
        .get()
        .await?;
    let role_ids: Vec<u64> = assignments.iter().map(|assignment| assignment.role_id).collect();

    if role_ids.is_empty() {
        return Ok(Workspace {
            roles: Vec::new(),
            modules: Vec::new(),
            units: UnitAccess::Only(Vec::new()),
        });
    }

    let roles = Role::query().filter(Role::id.is_in(&role_ids)).get().await?;

    let modules = if roles.iter().any(|role| role.is_super_admin) {
        Module::ALL.to_vec()
    } else {
        let granted: Vec<Module> = RolePermission::query()
            .filter(RolePermission::role_id.is_in(&role_ids))
            .filter(RolePermission::action.eq(Action::View))
            .get()
            .await?
            .into_iter()
            .map(|permission| permission.module)
            .collect();
        Module::ALL
            .into_iter()
            .filter(|module| granted.contains(module))
            .collect()
    };

    let units = if assignments
        .iter()
        .any(|assignment| assignment.business_unit_id.is_none())
    {
        UnitAccess::All
    } else {
        let mut units: Vec<u64> = assignments
            .iter()
            .filter_map(|assignment| assignment.business_unit_id)
            .collect();
        units.sort_unstable();
        units.dedup();
        UnitAccess::Only(units)
    };

    Ok(Workspace {
        roles: roles.into_iter().map(|role| role.name).collect(),
        modules,
        units,
    })
}
