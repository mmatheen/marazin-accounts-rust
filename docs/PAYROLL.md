# Payroll (Phase 1, spec section 4)

Payroll lives in its own modules and builds on the foundations (units, permissions, audit log, approvals) and the
`payroll-engine` crate, which does every calculation. Nothing here posts to the ledger: in Phase 1 the payroll journal
is exported for Zoho Books (spec 4.6). Posting through `crate::actions::ledger` is a Phase 2 follow-up.

## Where things are

| Area | Code |
| --- | --- |
| Tables | `database/migrations/2026_12_05_2000*`–`2007*` |
| Models | `src/models/payroll/` |
| Workflows (attendance, leave, runs, approvals, outputs, reports) | `src/actions/payroll/` |
| Pure helpers (money, dates, CSV, PDF, punch files, bank files) | `src/support/payroll/` |
| API handlers | `src/http/handlers/payroll/`, routed under `/api/payroll` in `src/routes/api.rs` |
| Screens | `src/http/handlers/payroll_web/` (routed under `/payroll` in `src/routes/web.rs`) and `resources/js/pages/Payroll/`. Each screen handler calls the matching API handler, so permissions, validation and audit live in one place |
| Approval outcomes | `src/listeners/payroll.rs` |
| Payslip email | `src/mail/payslip.rs` |
| Settings | `src/config/payroll.rs` (`PAYROLL_*` in `.env`) |
| Tests | `tests/payroll.rs` |

## The monthly flow

1. Import the fingerprint file: `POST /api/payroll/attendance-imports` (multipart `file`). Punches are stored once,
   then each employee's days are rebuilt. Late arrivals, half days, absences and missed punches become exceptions.
2. Resolve exceptions: `PATCH /api/payroll/attendance-days/{id}` sends a correction for approval. Approved leave turns
   absences into leave.
3. Create the run: `POST /api/payroll/payroll-runs` with `business_unit_id` and `period` (`2026-11`). Add variable pay
   (commission, OT hours, incentives, arrears) with `POST /payroll-runs/{id}/inputs`.
4. Calculate: `POST /payroll-runs/{id}/calculation`. This is refused while any attendance day in the window is still
   pending. Each payslip shows its change against last month and its warnings.
5. Submit: `POST /payroll-runs/{id}/submission` goes through the approval engine as a `payroll_run`.
6. Lock: `POST /payroll-runs/{id}/lock` (needs Payroll › Approve) recovers loan and advance instalments.
7. Outputs: payslip PDFs and emails (`/payslips/{id}/pdf`, `/payroll-runs/{id}/deliveries`), the bank file
   (`/payroll-runs/{id}/bank-file`), the Zoho journal (`/payroll-runs/{id}/journal?format=csv`), the EPF/ETF/APIT
   returns (`/returns/{epf|etf|apit}?period=2026-11`), APIT certificates (`/employees/{id}/apit-certificate?year=2026`)
   and reports (`/reports/{register|cost|statutory|loans|leave|ytd}`).
   Returns and reports answer `?format=csv` as well as JSON.

Bonus, arrears and correction runs are off-cycle: they pay only the difference against what locked runs already paid
for that month. A final settlement run pays a leaver up to their last working day and recovers loans in full.

Academy staff-mentor payouts approved on the `payroll` channel are picked up by the mentor payout unit's regular run
(or a leaver's final settlement) for the employee linked on `academy_mentors.employee_id`. Every approved, unpaid payout
whose `through_on` falls on or before the end of the run's month is paid as a MENTOR earning. Locking the run sets the
payout's `paid_on` to the run's pay date; `payroll_run_id` records which run paid it (`src/actions/payroll/mentor_payouts.rs`).

Staff paid by both units have an employment in each. By default (`PAYROLL_MULTI_UNIT_POLICY=combined`) EPF and APIT
are worked out on their combined pay, and each unit's run keeps only its share.

## Guesses to confirm

Every guess is marked `GUESS(...)` in the code, with the spec's input or open-decision number. Each is a seed row, a
setting or one function, so changing it is local.

| Guess | Spec ref | Where to change it |
| --- | --- | --- |
| Combined pay across units for EPF and APIT, then split per unit | Open decision 2 | `PAYROLL_MULTI_UNIT_POLICY` |
| Salary components and their EPF/APIT flags (BASIC, ALLOW, TRAVEL, OT, COMMISSION, INCENTIVE, MENTOR, ARREARS, BONUS, OTHER_DED) | Input 9 | `salary_components` seed, or `/api/payroll/salary-components` |
| Rates from April 2025 (EPF 8%/12%, ETF 3%, APIT relief 150,000 a month, 6–36% bands), cents rounding | Input 14 | `statutory_rate_sets` seed, or `/api/payroll/statutory-rate-sets` |
| Leave types: Annual 14, Casual 7, Medical 7, No-pay; calendar leave year, no carry-forward | Input 10 | `leave_types` seed, `actions/payroll/leave.rs` |
| Late, half-day and OT rules (late from shift start once past grace; half day after 240 minutes; OT after 30 minutes past shift end; no OT on holidays or off days) | Input 11 | `actions/payroll/attendance.rs::classify`, per-employee shift fields |
| Days before joining or after leaving are no-pay days | Input 11 | `actions/payroll/runs.rs` |
| Attendance window is the calendar month | Input 12 | `attendance_from`/`attendance_to` on each run |
| Fingerprint file is ZKTeco `attlog` or `user_id,date time` CSV | Input 7 | `support/payroll/punch_file.rs` |
| Bank file is a generic CSV | Input 13 | `bank_file_templates`, or `/api/payroll/bank-file-templates` |
| Zoho journal layout and account names | Spec 4.6 | `payroll_journal_accounts` seed, `actions/payroll/outputs.rs::journal_csv` |
| EPF/ETF/APIT return columns follow the paper forms | Input 14 | `actions/payroll/reports.rs` |
| WhatsApp payslips are marked `whatsapp_pending` until a provider is chosen | Input 15 | `http/handlers/payroll/payslip_deliveries.rs` |
| Loans are interest free, with no cap | Open decision 5 | `http/handlers/payroll/staff_loans.rs` |
| Academy mentor payouts are paid by the MA unit's runs | Spec 5 | `PAYROLL_MENTOR_PAYOUT_UNIT` |
| Variance flag at 10% change in net pay | Spec 4.5 | `PAYROLL_VARIANCE_THRESHOLD` |

## Not in this change

- Posting the payroll journal to the new ledger (Phase 2).
- Sending WhatsApp payslips.
