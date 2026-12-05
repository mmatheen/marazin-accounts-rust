# Billing and purchases

Spec sections 6.1 and 6.2. Both post through `crate::actions::ledger` (see LEDGER.md). Accrual entries are posted when a document is issued; a separate Cash entry is posted when money moves, recognising revenue or expense in proportion to the original document (`ledger::proportional_lines`).

## Billing (`crate::actions::billing`)

| Step | Number | Ledger |
| --- | --- | --- |
| Quotation submitted, approved, converted | `QT` | none; conversion creates a project + cost centre and a draft invoice |
| Invoice issued | `INV` | Accrual: Dr receivables, Dr discounts, Cr revenue by invoice type (advance → customer advances) |
| Payment received | `RCT` | Accrual: Dr bank, Cr receivables (unallocated → customer advances). Cash: Dr bank, Cr revenue share |
| Credit note | `CN` | Accrual reversal of the invoice's share |
| Refund (needs Refund approval) | | Dr receivables/advances, Cr bank |

Recurring invoices are raised daily at 06:00 Colombo time; overdue invoices get a weekly reminder event (`InvoiceOverdue`).

## Purchases (`crate::actions::purchases`)

| Step | Number | Ledger |
| --- | --- | --- |
| Bill approved | `BILL` | Accrual: Dr expense lines, Cr payables |
| Expense approved (paid at once) | `EXP` | Both bases: Dr expense lines, Cr the account it was paid from |
| Vendor payment | `PAY` | Accrual: Dr payables, Cr bank, FX difference to exchange gain/loss. Cash: Dr expense share, Cr bank |
| Vendor credit | `VC` | Accrual: Dr payables, Cr expense share |

- Vendors are shared by both units.
- Every bill and expense goes through the Expense approval rule; with no rule for the amount it posts at once. An expense needs its receipt attached (`POST /api/bills/{bill}/attachment`, PDF or image up to 10 MB) before it can be submitted.
- Foreign currency: give `currency`, `exchange_rate` (to LKR) and each line's `foreign_amount_cents`; the LKR amount is computed. Payments state the LKR that actually left the account; any difference is an exchange gain or loss.
- Splits: a line takes `splits` by `percent` (adding to 100) or LKR `amount_cents` (adding to the line), each naming a unit and/or cost centre. A share for the other unit is posted in the paying unit as Dr due from other unit, and in the other unit as a `bill_split` entry: Dr expense, Cr due to other unit.

## Guesses to confirm

- A split share is posted to the other unit on both bases at the bill date, not when the paying unit settles it.
- Approval for bills uses the Expense transaction type; spec names no separate type for vendor bills.
- Payment methods: cash, bank transfer, card, cheque, online.
