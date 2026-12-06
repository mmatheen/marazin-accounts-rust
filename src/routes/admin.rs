//! Administration screens: users and roles, the audit log and changing your own password.

use laravel::prelude::*;

use crate::http::handlers::admin_web::{audit_log, passwords, role_assignments, role_permissions, roles, users};

pub fn routes(route: &mut Router) {
    route.get("/users", users::index);
    route.post("/users", users::store);
    route.post("/users/{user}/role-assignments", role_assignments::store);
    route.delete("/role-assignments/{role_assignment}", role_assignments::destroy);
    route.post("/roles", roles::store);
    route.put("/roles/{role}/permissions", role_permissions::update);
    route.get("/audit", audit_log::index);
    route.put("/password", passwords::update);
}
