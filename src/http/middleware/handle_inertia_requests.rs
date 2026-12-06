use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::access;
use crate::approvals;
use crate::http::handlers::selected_unit;
use crate::models::{BusinessUnit, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let name = laravel::config().app.name.clone();
        let status = request
            .session()
            .ok()
            .and_then(|session| session.get::<String>("status"));
        let user: Option<User> = request.user().await?;

        let Some(user) = user else {
            return Ok(props! { name, status, auth => json!({ "user": null }) });
        };

        let workspace = access::workspace(&user).await?;
        let units: Vec<_> = BusinessUnit::query()
            .get()
            .await?
            .into_iter()
            .filter(|unit| workspace.units.includes(unit.id))
            .map(|unit| json!({ "id": unit.id, "code": unit.code, "name": unit.name }))
            .collect();
        let selected = match units.as_slice() {
            [only] => only["id"].as_u64(),
            _ => request
                .session()
                .ok()
                .and_then(selected_unit::current)
                .filter(|id| units.iter().any(|unit| unit["id"].as_u64() == Some(*id))),
        };

        Ok(props! {
            name,
            status,
            auth => json!({
                "user": { "id": user.id, "name": user.name, "email": user.email },
                "roles": workspace.roles,
            }),
            permissions => workspace.modules,
            units,
            unit => selected,
            pendingApprovals => inertia::lazy(async move || {
                approvals::awaiting(&user).await.map(|waiting| waiting.len()).unwrap_or(0)
            }),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
