//! Who approves payroll work (spec section 9, decision 4).
//!
//! Matheen (2026-12-06): a run can need the Head of Finance alone, and sometimes several levels such as Head of
//! Finance, COO and CEO. Each payroll transaction type therefore has a chain of roles for every request, plus an
//! optional amount above which a longer chain applies. Both are stored as company-wide approval rules, so the
//! approval engine needs no change; saving a chain retires the old rules so pending requests keep the chain they
//! started with.

use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use serde::{Deserialize, Serialize};

use crate::models::{ApprovalRule, ApprovalRuleLevel, Role, TransactionType};

pub const PAYROLL_TYPES: [TransactionType; 5] = [
    TransactionType::PayrollRun,
    TransactionType::SalaryChange,
    TransactionType::LoanOrAdvance,
    TransactionType::LeaveRequest,
    TransactionType::AttendanceCorrection,
];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Chain {
    /// Roles that approve every request, in order. Empty means requests are approved at once.
    pub roles: Vec<u64>,
    /// From this amount up, `above_roles` approve instead.
    pub threshold: Option<Decimal>,
    pub above_roles: Vec<u64>,
}

/// The chain currently in force for a type, read back from its active company-wide rules.
pub async fn chain(transaction_type: TransactionType) -> laravel::Result<Chain> {
    let rules = ApprovalRule::query()
        .filter(ApprovalRule::transaction_type.eq(transaction_type))
        .filter(ApprovalRule::business_unit_id.is_null())
        .filter(ApprovalRule::is_active.eq(true))
        .order_by(ApprovalRule::min_amount.asc())
        .get()
        .await?;

    let mut chain = Chain::default();
    for (index, rule) in rules.iter().enumerate() {
        let roles = roles_of(rule.id).await?;
        if index == 0 && rule.min_amount == Decimal::from(0) {
            chain.roles = roles;
        } else {
            chain.threshold = Some(rule.min_amount.clone());
            chain.above_roles = roles;
        }
    }
    Ok(chain)
}

pub async fn save(transaction_type: TransactionType, chain: &Chain) -> laravel::Result<()> {
    db::transaction(async |_| {
        let old = ApprovalRule::query()
            .filter(ApprovalRule::transaction_type.eq(transaction_type))
            .filter(ApprovalRule::business_unit_id.is_null())
            .filter(ApprovalRule::is_active.eq(true))
            .get()
            .await?;
        for mut rule in old {
            update!(rule { is_active: false }).await?;
        }

        let threshold = chain.threshold.clone().filter(|_| !chain.above_roles.is_empty());
        if !chain.roles.is_empty() {
            let cent: Decimal = "0.01".parse().map_err(|_| laravel::Error::msg("bad decimal"))?;
            let max_amount = threshold.clone().map(|t| t - cent);
            add_rule(transaction_type, Decimal::from(0), max_amount, &chain.roles).await?;
        }
        if let Some(threshold) = threshold {
            add_rule(transaction_type, threshold, None, &chain.above_roles).await?;
        }
        Ok(())
    })
    .await
}

async fn add_rule(
    transaction_type: TransactionType,
    min_amount: Decimal,
    max_amount: Option<Decimal>,
    roles: &[u64],
) -> laravel::Result<()> {
    let rule = create!(ApprovalRule {
        transaction_type,
        min_amount,
        max_amount,
        is_active: true,
    })
    .await?;
    for (index, role_id) in roles.iter().enumerate() {
        create!(ApprovalRuleLevel {
            approval_rule_id: rule.id,
            level: index as i32 + 1,
            role_id: *role_id,
        })
        .await?;
    }
    Ok(())
}

async fn roles_of(rule_id: u64) -> laravel::Result<Vec<u64>> {
    ApprovalRuleLevel::query()
        .filter(ApprovalRuleLevel::approval_rule_id.eq(rule_id))
        .order_by(ApprovalRuleLevel::level.asc())
        .pluck(ApprovalRuleLevel::role_id)
        .await
}

/// Role ids by name, for seeding.
pub async fn role_id(name: &str) -> laravel::Result<Option<u64>> {
    Ok(Role::first_where(Role::name.eq(name)).await?.map(|role| role.id))
}
