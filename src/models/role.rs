use laravel::model::{BelongsTo, HasMany, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{BusinessUnit, Location, User};

/// The modules a permission can be granted on. Stored as snake_case text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Module {
    Users,
    Roles,
    Approvals,
    AuditLog,
    Settings,
    Employees,
    Attendance,
    Payroll,
    Ledger,
    Banking,
    Purchases,
    Billing,
    Academy,
    Investors,
    Reports,
}

impl Module {
    pub const ALL: [Module; 15] = [
        Module::Users,
        Module::Roles,
        Module::Approvals,
        Module::AuditLog,
        Module::Settings,
        Module::Employees,
        Module::Attendance,
        Module::Payroll,
        Module::Ledger,
        Module::Banking,
        Module::Purchases,
        Module::Billing,
        Module::Academy,
        Module::Investors,
        Module::Reports,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    View,
    Create,
    Edit,
    Delete,
    Approve,
    Export,
    Print,
}

impl Action {
    pub const ALL: [Action; 7] = [
        Action::View,
        Action::Create,
        Action::Edit,
        Action::Delete,
        Action::Approve,
        Action::Export,
        Action::Print,
    ];
}

#[model]
pub struct Role {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    #[default]
    pub is_super_admin: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub permissions: HasMany<RolePermission>,
}

#[model]
pub struct RolePermission {
    pub id: u64,
    pub role_id: u64,
    pub module: Module,
    pub action: Action,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub role: BelongsTo<Role>,
}

/// Grants a role to a user, either in every unit (`business_unit_id` is null) or in one unit,
/// optionally narrowed to a location.
#[model]
pub struct RoleAssignment {
    pub id: u64,
    pub user_id: u64,
    pub role_id: u64,
    pub business_unit_id: Option<u64>,
    pub location_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub role: BelongsTo<Role>,
    #[belongs_to]
    pub business_unit: BelongsTo<Option<BusinessUnit>>,
    #[belongs_to]
    pub location: BelongsTo<Option<Location>>,
}
