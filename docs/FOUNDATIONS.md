# Foundations: units, auth, permissions, audit log, approvals

How the cross-cutting pieces fit together, for anyone building a module on top of them.

## Organisation (spec section 2)

| Table | Model | Notes |
| --- | --- | --- |
| `business_units` | `models::BusinessUnit` | `id` (`u64`), `code` (`MA`, `SW`), `name`. Seeded: MA = Marazin Academy, SW = Software & Marketing Unit |
| `locations` | `models::Location` | `business_unit_id` (nullable), `name`. Seeded: Kalmunai onsite, Online (both under MA, a guess) |

Reference a unit with `table.foreign_id("business_unit_id").constrained()`. Look one up by code, never by a hard-coded id: `BusinessUnit::first_where(BusinessUnit::code.eq("MA"))`.

The `reference_data` seeder (units, locations, starter roles) runs once per test database (`src/testing.rs`) and as part of `db:seed`.

## Authentication

- **Web (Inertia):** session guard. `GET /login`, `POST /login`, `POST /logout`; protect routes with `laravel::auth::Authenticate` and take `Authenticated<User>`.
- **Mobile / API:** `POST /api/tokens` `{email, password, device_name}` returns `{token, user}`. Send `Authorization: Bearer <token>`. Protect API routes with `Authenticate::via::<crate::http::guards::ApiTokens>()`. Only the SHA-256 hash of a token is stored (`api_tokens`).
- In tests, `.acting_as(&user)` works on both.

## Permissions (`crate::access`)

Roles are data (`roles`, `role_permissions`), granted per module and action. A user holds roles through `role_assignments`, either company-wide (`business_unit_id` null) or in one unit (optionally one location).

```rust
use crate::access;
use crate::models::{Action, Module};

access::authorize(&user, Module::Payroll, Action::Approve, Some(unit_id)).await?; // 403 if not allowed
let ok = access::allows(&user, Module::Reports, Action::View, None).await?;     // None = company-wide
let units = access::units_for(&user, Module::Academy, Action::View).await?;     // UnitAccess::All or Only(ids), to filter lists
```

`Module`: users, roles, approvals, audit_log, settings, employees, attendance, payroll, ledger, banking, purchases, billing, academy, investors, reports. Add a variant when a module needs its own permissions.
`Action`: view, create, edit, delete, approve, export, print. A super admin role passes every check.

Starter roles (from the spec) are seeded with a guessed permission set; see `database/seeders/roles.rs`.

## Audit log (`crate::audit`)

Append-only `audit_logs` table: a PostgreSQL trigger rejects `UPDATE`, `DELETE` and `TRUNCATE`. The IP address and user agent are captured per request by the `audit::capture_device` middleware.

```rust
use crate::audit::{self, Entry};

audit::record(
    Some(&user),
    Entry::new("salary.changed", "employee", employee.id)
        .unit(unit_id)
        .before(&old)   // any Serialize
        .after(&new),
)
.await?;
```

Call it inside the same `db::transaction` as the change, so both commit or roll back together. It is explicit, not hooked onto model events, so each module decides what is worth recording.

## Approval engine (`crate::approvals`)

Tables: `approval_rules` (transaction type, optional unit, amount band), `approval_rule_levels` (level 1..n, the role that signs each off), `approval_requests`, `approval_actions`.

```rust
use crate::approvals::{self, NewApproval};
use crate::models::TransactionType;

let request = approvals::submit(&user, NewApproval {
    transaction_type: TransactionType::Refund,
    business_unit_id: unit_id,
    amount,                          // laravel::numeric::Decimal
    subject_type: "refund".into(),   // your table or model name
    subject_id: Some(refund.id),
    summary: "Refund for ...".into(),
    payload: serde_json::json!({ /* what the approver needs to see */ }),
}).await?;
```

Then react to the outcome with a listener, matching on the request's `subject_type`:

```rust
#[listener]
async fn post_approved_refund(event: Event<ApprovalGranted>) -> laravel::Result<()> {
    let request = ApprovalRequest::find_or_fail(event.approval_request_id).await?;
    if request.subject_type != "refund" { return Ok(()); }
    // post it...
    Ok(())
}
```

Events (`crate::events`): `ApprovalGranted` (final level signed off, or no rule applied), `ApprovalRejected` (with reason), `ApprovalAwaiting` (a new level needs someone; notifications hook in here).

`TransactionType`: refund, discount, expense, fund_transfer, invoice_edit_after_payment, posted_entry_edit, payroll_run, salary_change, loan_or_advance, manual_journal, period_reopen. Add variants as modules need them (e.g. attendance_correction, leave_request, commission).

Mobile endpoints (bearer token): `GET /api/approvals` (waiting on me), `POST /api/approvals/{id}/approve`, `POST /api/approvals/{id}/reject` `{reason}`, `POST /api/approvals/{id}/resubmit` `{payload?}`.

## Guesses to confirm

1. **No matching rule means approved at once.** An expense under the limit has no rule covering it, so it goes straight through and `ApprovalGranted` fires.
2. **A unit-specific rule beats a company-wide one** when both cover the amount.
3. **Nobody approves their own request**, and a super admin can't skip levels: each level needs someone holding that level's role in the request's unit (or company-wide).
4. **A resubmitted request starts again at level 1.**
5. Starter role permissions in `database/seeders/roles.rs` are a first pass, to be checked against how the team actually works.
6. Not built yet: field-level hiding (e.g. salaries), location-scoped enforcement, period locking, notifications delivery, and screens for managing roles and rules (seeders and the database for now).
