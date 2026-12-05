# Billing, purchases and banking

Spec sections 6.1, 6.2 and 6.3. Both post through `crate::actions::ledger` (see LEDGER.md). Accrual entries are posted when a document is issued; a separate Cash entry is posted when money moves, recognising revenue or expense in proportion to the original document (`ledger::proportional_lines`).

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

## Banking and cash (`crate::actions::banking`)

- `open_account` creates a bank account (ledger code 1201+), petty cash box (1121+) or card (2111+, a liability) with its own unit-only ledger account. Opening or editing one needs Banking approve rights. Other modules should post money movements to `MoneyAccount::account_id`.
- Fund transfers (`request_transfer`) go through FundTransfer approval and post on approval (Both basis). Between units, the sending unit books Dr due from other unit and the receiving unit Dr bank, Cr due to other unit.
- Petty cash: vouchers (`PCV`, Dr expense, Cr box, receipt optional as multipart `receipt`), top-up to the box's float as a transfer, and cash counts that write any difference to cash over and short (5520).
- Statements: CSV, XLSX or XLS. The header row is found within the first 15 rows; it needs a date and description column and either an amount column or debit and credit columns. Dates DD/MM/YYYY, YYYY-MM-DD and similar; amounts may use commas, brackets or a DR/CR suffix.
- Matching on import: first an unmatched book line on the account with the same amount within 3 days, then the first bank rule whose text the description contains (posts a Both entry against the rule's account). The rest wait for `POST /api/bank-statement-lines/{line}/match` with a `journal_line_id` or an `account_id`.
- Reconciliation passes when every statement line up to the date is matched and the book balance less uncleared book items equals the statement balance; matched lines become reconciled. `GET /api/money-accounts/{id}/balance?as_of=&statement_balance_cents=` previews it.
- `academy.payhere_clearing` maps to 1150 for PayHere receipts awaiting settlement.

## Guesses to confirm

- A split share is posted to the other unit on both bases at the bill date, not when the paying unit settles it.
- Approval for bills uses the Expense transaction type; spec names no separate type for vendor bills.
- Payment methods: cash, bank transfer, card, cheque, online.
- Company cards are credit cards (a liability). Statement imports are LKR only; transfers need both accounts in the same currency.
- Every transfer, including top-ups, goes through the FundTransfer rule; set a rule minimum to let small ones through.
