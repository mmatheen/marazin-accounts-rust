# Investors, budgets, reports, notifications and integrations

Spec sections 7 and 8. Built on the foundations in `docs/FOUNDATIONS.md` (units, roles, API tokens, audit log, approvals).

## Period actuals: the hand-off between modules

`period_actuals` holds one figure per scope, month and metric. Investor statements, budget vs actual and the owner dashboard read only from here.

| Column | Meaning |
| --- | --- |
| `business_unit_id` | The unit the figure belongs to, for permission scoping |
| `scope_type`, `scope_id` | `unit` (scope_id = business unit id), `course`, `batch`, `project`, `product` |
| `period` | First day of the month |
| `metric` | `revenue`, `expenses`, `net_profit_cash`, `net_profit_accrual`, `collections`, `leads`, `students`, `first_payments` |
| `source` | `manual` today; the ledger and Academy modules write their own source name |

While Zoho is the book of record (until Phase 4) the accounts team enters figures with `PUT /api/period-actuals`. Once the ledger is live, a job fills the money metrics from `actions::ledger::trial_balance` and the Academy module fills leads, students and first payments. Course, batch and project scopes are expected to map to the ledger's `cost_centre_id`.

## API (bearer token from `POST /api/tokens`)

| Method and path | What it does | Permission |
| --- | --- | --- |
| `GET /api/dashboard` | Owner dashboard for the mobile app: month to date per unit, pending approvals | Reports view, per unit |
| `POST /api/devices`, `DELETE /api/devices` | Register or forget a phone's push token | Signed in |
| `GET, POST /api/investors`, `GET /api/investors/{id}` | Investors | Investors view / create, company-wide |
| `GET, POST /api/investors/{id}/agreements` | Agreements | Investors create in the agreement's unit |
| `GET /api/investor-agreements/{id}` | Agreement with statements, payouts and payable balance | Investor themself, or Investors view in the unit |
| `GET, POST /api/investor-agreements/{id}/statements` | Generate a month's statement `{period}` | Investors edit in the unit |
| `GET, POST /api/investor-agreements/{id}/payouts` | Record a payout made | Investors edit in the unit |
| `GET /api/investor-statements/{id}/export?format=pdf\|xlsx` | Statement as PDF or Excel | As for the agreement |
| `GET /api/my/investments` | The signed-in investor's own agreements | Linked investor |
| `GET, PUT /api/period-actuals` | Read or enter a month's figures | Reports view / Ledger edit, per unit |
| `GET, POST /api/budgets`, `GET /api/budgets/{id}` | Budgets with lines; show includes budget vs actual | Ledger create / Reports view, per unit |
| `GET /api/budgets/{id}/export?format=pdf\|xlsx` | Budget vs actual report | Reports view |
| `GET /api/financial-reports/{statement}` | `profit-and-loss`, `balance-sheet`, `cash-flow`, `trial-balance`, `general-ledger` (needs `account_id`), `day-book`. Filters: `business_unit_id` (omit for consolidated), `from`, `to`, `basis`, `location_id`, `cost_centre_id`, `format=pdf\|xlsx\|json` | Ledger view; consolidated needs a company-wide role |
| `POST /api/payhere/notify` | PayHere's server callback (no token; signature checked) | Public |

A user linked to an investor (`investors.user_id`) only ever sees that investor's agreements, whatever roles they hold.

## Reports (`support::reports`)

Build a `Report` (title, detail lines, columns, rows with section and total rows) and call `report.respond(name, format)`, which returns a PDF, an Excel file or the report as JSON (for the web and mobile screens). PDFs use the standard Helvetica font, so text outside Latin-1 (Sinhala, Tamil) prints as `?` until a font is embedded. Report builders live in `src/reports/`.

## Notifications (`notifications`)

Build a `Contact` from your own record and send a notification: `notification::to(&contact).queue(PaymentReceipt { .. })`. `Contact::for_user` covers staff and their registered phones.

| Notification | Channels |
| --- | --- |
| `PaymentReceipt` | SMS; WhatsApp when `prefers_whatsapp` |
| `InstalmentReminder` | SMS |
| `PayslipReady` | Email when `prefers_email`, WhatsApp (with PDF link) when `prefers_whatsapp` |
| `InvestorStatementReady` | Email |
| `ApprovalNeeded` | Push, sent automatically to the next level's approvers on `ApprovalAwaiting` |

Drivers default to `log`. Configure `SMS_GATEWAY_DRIVER=notify_lk`, `WHATSAPP_DRIVER=meta` and the credentials in `.env.example` to send for real.

## PayHere

`support::payhere::checkout` signs the fields a payment page posts to PayHere. `POST /api/payhere/notify` verifies `md5sig`, stores the payment in `online_payments` and dispatches `OnlinePaymentReceived` on success for the Academy module to match the invoice and set `matched_at`.

## Zoho Books migration

`laravel zoho:import <folder>` stages every CSV in a Zoho export folder into `zoho_records` (one row per CSV row, re-runnable) and seeds `zoho_account_mappings` from the chart of accounts. It reports how many Zoho accounts still lack a target `account_code`. Posting the staged history into the ledger, and the trial balance comparison at cut-over, come once the ledger is merged and the mapping is signed off.

## Guesses to confirm

1. **Minimum payout as an advance** pays at least the minimum every month and recovers advances only from the share above the minimum. A guaranteed minimum is never recovered.
2. **Loss carry-forward** nets earlier losses against later profit before the share is taken.
3. **Statements are sequential**: an earlier month can't be regenerated once a later one exists.
4. **Rounding** is to cents, half to even.
5. **Payout frequency** is stored but every statement shows the month's payout due; quarterly or yearly payment is a matter of when payouts are recorded.
6. **SMS gateway** Notify.lk and **WhatsApp provider** Meta Cloud API are placeholders until Marazin names its providers (spec 9, item 15). Template names `payment_receipt` and `payslip_ready` must be registered with WhatsApp.
7. **PayHere** signature formulas follow PayHere's published checkout docs; test against the sandbox before going live.
8. **Push** has only a log driver. Firebase Cloud Messaging needs a service account from Marazin's Firebase project.
9. **Cash accounts** for the cash flow statement are those with codes starting 11 or 12 in the chart of accounts. The cash flow uses the direct method on cash-basis entries.
10. **Balance sheet profit**: profit isn't closed into retained earnings by an entry, so the balance sheet shows earlier years' profit and the year-to-date profit as separate equity lines, using an April to March year.
