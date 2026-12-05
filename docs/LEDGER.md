# General ledger: how modules post

Spec section 6.4. Every module (billing, purchases, banking, payroll, Academy, investors) writes to the books only through `crate::actions::ledger`. Amounts are LKR in integer cents (`i64`).

## Posting

```rust
use crate::actions::ledger::{self, Line, Posting};
use crate::models::Basis;

let entry = ledger::post(
    Posting::new(unit_id, location_id, date, "academy_receipt", "Receipt MA-RCT-0001")
        .source_id(receipt.id)
        .basis(Basis::Accrual)
        .line(Line::debit(bank_account_id, 15_000_00))
        .line(Line::credit("academy.receivables", 15_000_00).cost_centre(Some(batch_centre.id))),
)
.await?;
```

- **Accounts** are given by id (`Line::debit(account.id, ..)` or `Line::debit(&account, ..)`) or by a symbolic key (`"academy.receivables"`). Keys resolve through `ledger_account_mappings`: a mapping for the unit wins over the shared one (unit null). The draft key list is in `database/migrations/2026_12_06_100100_seed_chart_of_accounts.rs`; ask the ledger thread to add keys rather than inserting your own.
- **Idempotent:** posting the same `(source_type, source_id, basis)` again returns the existing entry, so retries are safe. Call `post` inside your own `db::transaction` so the entry commits with your record.
- **Refused with a 422 `LedgerError`:** fewer than two lines, a line that isn't one-sided, unbalanced totals, an unknown key or account, an account owned by another unit, an unknown location, or a date in a closed month.
- **Numbering:** posted entries get `MA-JV-0001` / `SW-JV-0001`. `crate::actions::numbering::next(unit_id, "INV")` gives any module its own per-unit series (`SW-INV-0001`).
- **Tags:** each line takes `.location(id)` (defaults to the posting's), `.cost_centre(Some(id))`, `.counterparty_unit(id)` for inter-unit lines, `.description(..)`, and `.foreign("USD", cents, rate)` for the original currency of an LKR line.
- **Cost centres:** `ledger::cost_centre_for(unit_id, "batch", batch_id, "Batch name")` finds or creates the centre for your record (course, batch, project, client, product).

## Cash and accrual

Each entry has a `basis`. Accrual reports read `Both` + `Accrual`; cash reports read `Both` + `Cash`.

| Event | Post |
| --- | --- |
| Invoice, bill, instalment falling due, revenue recognition, accruals | `Accrual` |
| Payment received against an invoice | `Accrual`: Dr bank, Cr receivable. Plus `Cash`: Dr bank, Cr revenue (or the liability it settles) |
| Payment made against a bill | `Accrual`: Dr payable, Cr bank. Plus `Cash`: Dr expense, Cr bank |
| Pure cash movement (transfer, deposit, handover, cash expense paid at once) | `Both` |

## Corrections, drafts, periods

- Posted entries are never edited. `ledger::reverse(&entry, date, memo)` posts the mirror entry with `reversal_of_id`.
- `ledger::draft(posting)` saves without posting; `ledger::publish(entry)` posts it later (manual journals do this after approval).
- `ledger::close_period(unit, month, user)`, `ledger::reopen_period(..)` (only after a `period_reopen` approval), and `ledger::close_year(unit, date, user)` for April to March. Profit is not moved by a closing entry; reports carry it into retained earnings.

## Reading balances

`ledger::trial_balance(&BalanceFilter::as_of(to).unit(unit).from(from).basis(Basis::Cash))` returns debit and credit totals per account. Without `.unit(..)` the view is consolidated and leaves out inter-unit accounts (due from / due to), which cancel across the company. `ledger::account_lines(account_id, &filter)` returns the opening balance and lines with a running balance.

## API (bearer token)

| Method | Path | Notes |
| --- | --- | --- |
| GET | `/api/accounts` | Chart of accounts |
| POST, PATCH | `/api/accounts`, `/api/accounts/{id}` | Needs ledger approve rights (Head of Finance) |
| GET | `/api/accounts/{id}/ledger` | `business_unit_id`, `from`, `to`, `basis`, `location_id`, `cost_centre_id` |
| GET | `/api/trial-balance` | Same filters; no unit = consolidated (needs company-wide access) |
| GET, POST | `/api/journal-entries` | POST saves a manual journal and sends it for `manual_journal` approval |
| GET | `/api/journal-entries/{id}` | With lines |
| POST | `/api/journal-entries/{id}/reversal` | `{entry_date, memo}`; posts after `posted_entry_edit` approval |
| POST | `/api/period-closes`, `/api/year-end-closes` | `{business_unit_id, month}` |
| DELETE | `/api/period-closes/{id}` | Requests re-opening (`period_reopen` approval) |

## Recurring journals, opening balances, tax switch

- Recurring journals (`ledger::create_recurring`, `POST /api/recurring-journals`): the template is checked for balance and sent once for ManualJournal approval. Once approved, a daily job (06:15 Colombo) posts every due run, catching up missed ones, until `ends_on`. `PATCH` with `status` pauses, resumes or ends it.
- Opening balances (`ledger::post_opening_balances`, `POST /api/opening-balances`, ledger approve rights): one entry per unit on both bases; any difference goes to opening balance equity (3300). To correct it, reverse the entry and post again.
- VAT/SSCL switch (`GET/PATCH /api/business-units/{unit}/tax-settings`, ledger approve to change): off by default. When on, draft invoices add `tax_cents` (SSCL on the net, then VAT on net plus SSCL; rates 18% and 2.5% by default, editable) and issuing credits it to tax.output (2500).

## Guesses to confirm

1. One chart of accounts shared by both units, with every line tagged by unit. An account can be limited to one unit with `business_unit_id`. The seeded chart and key mappings are placeholders for Mr. Naaleer to replace.
2. Financial year runs April to March.
3. Cash-basis figures come from the separate `Cash` entries each module posts, rather than being derived from accrual entries.
4. Chart of accounts changes need the ledger approve permission.
5. Manual journals, reversals and re-openings take effect when `ApprovalGranted` fires; with no matching rule they apply at once.
6. Tax on purchases (input VAT) is not claimed automatically yet; bills post gross.
7. VAT is computed on the net plus SSCL, per invoice, rounded to the cent.
