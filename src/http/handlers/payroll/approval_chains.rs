use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::access;
use crate::actions::payroll::approval_chains::{self, Chain, PAYROLL_TYPES};
use crate::audit::{self, Entry};
use crate::models::{Action, Module, Role, TransactionType, User};

#[derive(Serialize)]
pub struct ChainView {
    pub transaction_type: TransactionType,
    #[serde(flatten)]
    pub chain: Chain,
}

#[derive(Serialize)]
pub struct Chains {
    pub chains: Vec<ChainView>,
    pub roles: Vec<Role>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct EditChain {
    /// Roles that approve every request, in order; empty approves at once.
    #[serde(default)]
    pub roles: Vec<u64>,
    /// From this amount up, `above_roles` approve instead (for example Head of Finance, COO, then CEO).
    #[validate(min_value(1))]
    pub threshold: Option<Decimal>,
    #[serde(default)]
    pub above_roles: Vec<u64>,
}

/// Who approves each kind of payroll request (spec section 9, decision 4).
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Chains>> {
    super::authorize_any(&user, Module::Approvals, Action::View).await?;
    let mut chains = Vec::new();
    for transaction_type in PAYROLL_TYPES {
        chains.push(ChainView {
            transaction_type,
            chain: approval_chains::chain(transaction_type).await?,
        });
    }
    let roles = Role::query().order_by(Role::name.asc()).get().await?;
    Ok(Json(Chains { chains, roles }))
}

/// Replaces one type's chain. Requests already waiting keep the chain they started with.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(transaction_type): Params<String>,
    Valid(input): Valid<EditChain>,
) -> laravel::Result<Json<ChainView>> {
    access::authorize(&user, Module::Approvals, Action::Edit, None).await?;
    let transaction_type = PAYROLL_TYPES
        .into_iter()
        .find(|t| serde_json::to_value(t).is_ok_and(|v| v == transaction_type.as_str()))
        .ok_or_else(|| laravel::abort(404))?;

    let known = Role::query().pluck(Role::id).await?;
    if input
        .roles
        .iter()
        .chain(&input.above_roles)
        .any(|id| !known.contains(id))
    {
        invalid!(roles => "Choose roles that exist.");
    }
    if input.threshold.is_some() != !input.above_roles.is_empty() {
        invalid!(threshold => "Give both an amount and the roles that approve above it, or neither.");
    }

    let chain = Chain {
        roles: input.roles,
        threshold: input.threshold,
        above_roles: input.above_roles,
    };
    let before = approval_chains::chain(transaction_type).await?;
    laravel::db::transaction(async |_| {
        approval_chains::save(transaction_type, &chain).await?;
        audit::record(
            Some(&user),
            Entry::new("approval_chain.updated", "approval_chain", None)
                .before(&ChainView {
                    transaction_type,
                    chain: before.clone(),
                })
                .after(&ChainView {
                    transaction_type,
                    chain: chain.clone(),
                }),
        )
        .await?;
        Ok(())
    })
    .await?;

    Ok(Json(ChainView {
        transaction_type,
        chain,
    }))
}
