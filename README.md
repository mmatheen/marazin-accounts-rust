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
