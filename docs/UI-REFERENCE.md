# UI reference: match the old Marazin Accounts app

Every web screen follows the look and organisation of Matheen's earlier app,
[mmatheen/marazin-accounts](https://github.com/mmatheen/marazin-accounts) (React + Supabase). This
file is the contract for screen-building work. Where the old app disagrees with the requirement
spec, the spec wins.

## Who owns what

- **Shared shell (one owner):** `resources/css/app.css` (theme tokens), `resources/js/layouts/AppLayout.tsx`,
  `resources/js/components/ui.tsx`, `resources/js/navigation.ts`, `resources/js/types/shared.ts`,
  `src/http/middleware/handle_inertia_requests.rs`, the dashboard page.
- **Module pages:** each module owns its own `resources/js/pages/<Module>/…`. To appear in the
  sidebar, add your items to `resources/js/navigation.ts` in the group shown below (that one-line
  edit is fine from any module).

## Layout shell

- **Left sidebar, 248px, fixed** (desktop `lg:` and up). Its background is the **colour of the selected
  business unit** (see tokens). Contents, top to bottom:
  1. Brand: white rounded square with "M" in the unit colour, "Marazin Accounts" / "Marazin (Pvt) Ltd".
  2. **Unit switcher** (radio list): Marazin Academy · Software & Marketing · All units (company view;
     only if the user can see more than one unit). Picking one re-colours the app and re-scopes lists.
  3. Grouped navigation (group title in small white/55% text, items with an icon and label, active item
     `bg-black/25` white medium text, pending count pill on Approvals).
  4. User footer: initials avatar, name, role names, change-password (key icon), sign out.
- **Mobile:** sticky top bar in the unit colour with a hamburger; the sidebar slides in as a drawer.
- **Content:** `lg:pl-[248px]`, centred `max-w-[1240px]`, padding `px-4 py-6 sm:px-6 lg:px-8 lg:py-8`.
- **Toasts:** bottom-right stack; flash messages (`inertia::flash("toast", …)`) show here, not inline.
- The CSS variable `--unit` holds the current unit colour; primary buttons, links, focus rings, active
  tabs and checkboxes use it.

## Navigation map (old menu → new routes)

| Group | Item (old label) | New route |
| --- | --- | --- |
| Overview | Dashboard · Approvals (count) | `/dashboard` · `/approvals` |
| Academy | Students · Courses and batches · Fee collections · Refunds · Mentor and agent pay · Mentors · Sales agents | `/academy/…` |
| Sales | Invoices · Clients · Quotes · Recurring invoices · Projects | `/sales/…` |
| Purchases and banking | Bills · Expenses · Vendors · Banking | `/purchases/…`, `/banking` |
| Accounting | Financial reports · Journals · Chart of accounts · Budgets · Investors | `/accounting/…`, `/investors` |
| Payroll | Payroll runs · Employees · Attendance · Leave · Loans and advances · Statutory and reports | `/payroll/…` (built) |
| Administration | Accounting settings · Payroll settings · Users and roles · Audit log | `/settings/…`, `/users`, `/audit` |

Items are shown only when the user has `view` on the item's permission module (shared prop
`permissions`). Use sentence case labels exactly as above.

## Visual tokens (`resources/css/app.css`)

Font **IBM Plex Sans**, base 14px / 1.5, antialiased. Tailwind v4 `@theme` colours:

| Token | Light | Use |
| --- | --- | --- |
| `canvas` | `#f3f4f6` | page background |
| `surface` | `#ffffff` | panels, inputs |
| `sunken` | `#f7f8fa` | table heads, row hover |
| `ink` / `muted` / `faint` | `#17202b` / `#586372` / `#8a94a3` | text levels |
| `rule` / `rule-strong` | `#e1e5ea` / `#c8cfd8` | borders |
| `academy` (+`-soft`) | `#0e5a43` | Marazin Academy |
| `software` (+`-soft`) | `#2b3a8c` | Software & Marketing |
| `group` (+`-soft`) | `#374150` | All units |
| `ok` `warn` `bad` `info` (+`-soft`) | `#17733a` `#8a5800` `#b42318` `#1f5fa8` | status |

Dark mode follows the OS, with a manual override (`data-theme` on `<html>`). Use only these tokens
(`bg-surface`, `text-muted`, `border-rule`, …), never raw `zinc-*`/`gray-*`, so dark mode works.
Numbers: class `num` (tabular, right-aligned, no wrap). Money is LKR with 2 decimals, no currency
symbol in tables (`<Money>`).

## Components (`@/components/ui`)

| Component | Notes |
| --- | --- |
| `PageHeader` | `title`, `description` (one plain sentence about the screen), `actions` (buttons right), `back` link. 22px semibold title. Every page starts with it. |
| `Panel` | White bordered card; optional `title` + `actions` header; `flush` for tables. |
| `Table` | Plain `<thead>/<tbody>`; sunken header row, 12.5px muted header text, `th.num` right-aligned; rows `hover:bg-sunken`. |
| `Button` | `variant` primary (unit colour) / secondary / ghost / danger, `size` sm/md, `icon`. One primary per screen. |
| `Badge` / `StatusBadge` | Tones neutral/ok/warn/bad/info. Status words: Draft, Calculated, Awaiting approval, Approved, Locked, Rejected, Pending. |
| `Field`, `Input`, `Select`, `Textarea`, `Checkbox` | Label above control, hint below in faint 12px; error in `bad`. 36px controls. |
| `Tabs` | Underlined tabs in the unit colour. Use for sub-views of one screen (see list below). |
| `Figure` | KPI: muted label, 22px tabular value, faint sub-line. Used in a 4-column strip on a Panel. |
| `Modal` | Native `<dialog>`, header/close, scrolling body, right-aligned footer buttons. Create/edit forms open in a modal from list screens. |
| `Empty` | Title + one-line hint + optional action, e.g. "No payroll runs yet". |
| `UnitTag` | Coloured dot + unit name; show beside rows only in the All units view. |
| `Money` | Formatted LKR amount; muted when zero if asked. |

## Screen patterns

- **List screen:** `PageHeader` (primary action e.g. "Add employee") → `Panel flush` with a filter bar
  (search input `max-w-xs`, selects, count on the right "12 people") → `Table` or `Empty`.
  First column is the record name as a unit-coloured link with a muted sub-line (number · id).
- **Detail screen:** back link, `PageHeader` with status badge and actions, KPI `Figure` strip, then `Tabs`.
- **Workflow status:** a stepper of pills (done = filled unit colour with a tick, current = outlined),
  e.g. payroll: Attendance → Calculated → Approved → Locked → Payslips sent.
- **Dashboard:** greeting ("Good morning, Matheen") + period and scope; finance KPI strip (cash and bank,
  owed to us, income this month, profit this month); payroll KPI strip (people on payroll, last net pay,
  employer cost, waiting for you); per-unit payroll card with stepper; "Needs attention" list with
  coloured dots linking to the work; payroll cost by unit table.
- Copy: plain sentences, sentence case, say what happens ("Locks the run; it can't be changed after").

Tabs used by the old app (use the same sub-views):
Approvals: Waiting for me · All pending · Decided. Employee: Employment and pay · Profile and bank ·
Attendance, leave and loans · History. Attendance: Month view · Exceptions · Import · Import history.
Leave: Requests · Balances. Loans: Open · All. Payroll run: Employees · Variable pay · Journal ·
Payslips and files. Reports: EPF return · ETF return · APIT schedule · Tax year summary · Cost by
department. Payroll settings: Pay rules · Salary components · EPF, ETF and APIT · Holidays · Leave types ·
Bank files · Approval rules · Units and departments. Users: Users · Roles and permissions.
Collections: Receipts · Due and overdue · Cash handover · Uncollectable. Mentor and agent pay: Mentor
payouts · Timesheets · Sales commission. Courses: Batches · Courses. Batch: Earned (accrual) · Cash.
Bills: To pay · All bills · Payments made. Banking: Accounts · Transfers · Reconcile · Petty cash counts.
Financial reports: Profit and loss · Balance sheet · Trial balance · Cash flow · Receivables aging ·
Payables aging · Day book · Budget vs actual. Investors: Agreements · Payouts.

## Features in the old app, mapped to the new one

Built in the new app's backend (screens are the module threads' job): all of payroll, attendance
(fingerprint import), leave, loans, Academy (students, courses, batches, collections, cash handover,
refunds, mentor payouts, timesheets, commission, PayHere), invoices, clients, quotes, recurring
invoices, bills, vendors, banking (accounts, transfers, reconcile, petty cash), journals, chart of
accounts, budgets, P&L / balance sheet / trial balance / cash flow / day book, investors, approvals
inbox, bank file templates, holidays, leave types, salary components, statutory rates.

**Gaps (old app has, new app lacks):**

| Feature | Owner |
| --- | --- |
| Receivables and payables aging reports | billing/banking/ledger |
| Budget vs actual as an on-screen report (only an export exists) | investors/reports |
| Expenses screen (quick expense entry separate from bills) | billing/banking/ledger |
| Sales projects screen (table exists, no API) | billing/banking/ledger |
| Attendance exceptions review (late, missing punch, unmatched fingerprint ID) | payroll |
| Pay rules settings (shift, late/OT rules, combined APIT switch) and APIT checker | payroll |
| Units and departments settings | shared shell (this thread) |
| Users and roles screens with a permission matrix, approval rules screen, audit log viewer (API too) | shared shell (this thread) |
| Change own password; light/dark switch | shared shell (this thread) |
| First sign-in choice: start empty or load sample data | not planned: test seeders cover training data |
