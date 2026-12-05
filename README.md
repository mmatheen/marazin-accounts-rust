# Marazin Accounts

Marazin (Pvt) Ltd's accounting system: separate books for Marazin Academy and the Software & Marketing Unit, with a consolidated view. Built on [Laravel for Rust](https://laravel.com/rust) (0.2, beta) and PostgreSQL.

## Getting started

Needs Rust 1.99+, Node.js and PostgreSQL.

```shell
cp .env.example .env            # then set DATABASE_URL
cargo run -- key:generate
cargo run -- migrate
cargo run -- db:seed            # units, locations, starter roles, admin@example.com / password
npm ci && npm run build
cargo run                       # http://127.0.0.1:8000
```

Tests: `cargo test` (needs the PostgreSQL database in `.env`).

See [docs/FOUNDATIONS.md](docs/FOUNDATIONS.md) for units, auth, permissions, the audit log and the approval engine.

## Payroll engine

`crates/payroll-engine` is the Sri Lankan payroll calculation engine (EPF/ETF, APIT, no-pay, late, OT, leave, loans and advances, staff paid by both business units). It is pure calculation with no database or HTTP, and the app calls it. Run its tests with `cargo test -p payroll-engine`. Open assumptions from the spec's section 9 are listed in `crates/payroll-engine/ASSUMPTIONS.md`.
