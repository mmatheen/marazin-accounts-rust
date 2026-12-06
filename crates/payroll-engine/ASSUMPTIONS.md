# Payroll engine: assumptions to confirm

Each item below is a guess made where the requirement specification (section 9) leaves a decision or input open. In the code, search for `GUESS(` to find the matching spot. Each one is a setting or a single function, so changing it does not change the engine's structure.

| # | Spec item | What the engine does now | Where |
|---|-----------|--------------------------|-------|
| 1 | Open decision 2: staff paid by both units | EPF/ETF and APIT are worked out on the person's combined pay, then split per unit in proportion to each unit's EPF base or APIT base. `MultiUnitPolicy::PerUnit` (each unit taxed alone) is also available for comparison. | `calc.rs` `MultiUnitPolicy` |
| 2 | Open decision 3: staff mentor payouts | Paid through payroll as the `MENTOR` earning: APIT taxable, not EPF liable. | `component.rs` `marazin_starter` |
| 3 | Open decision 5: staff loans | Interest free. The engine recovers the given instalment, capped at the balance, or the full balance on early or final settlement. Caps on amount and instalments (agreed 2026-12-06) are checked by the app when a loan is requested, not here. | `loans.rs` |
| 4 | Open decision 6: gratuity | Agreed 2026-12-06: calculated at exit. The app adds it to a final settlement as the `GRATUITY` earning; the engine treats it as any non-EPF, non-APIT earning. | app `actions/payroll/runs.rs` |
| 5 | Input 8: current salary sheet | Statutory amounts are rounded to cents (half away from zero). Whole-rupee rounding is one setting in the rate book. | `money.rs` `Rounding` |
| 6 | Input 9: EPF/APIT flags per allowance | The starter catalogue's flags follow common Sri Lankan practice (OT and bonus outside EPF earnings, almost all cash pay APIT taxable). Every flag needs the Head of Finance's yes or no. | `component.rs` `marazin_starter` |
| 7 | Input 10: leave policy | Leave beyond the available balance becomes no-pay. Leave with no balance row counts as zero balance. Carry-forward is left to the leave module. | `attendance.rs` `apply_leave` |
| 8 | Input 11: no-pay, late and OT rules | No-pay divides prorated components by a per-employee divisor (default 30, or the month's working days). Late minutes are deducted at the per-minute rate of basic, or a flat rate. OT is a multiple (e.g. 1.5x) of the hourly rate of basic, or a flat hourly amount. Daily grace minutes are applied upstream by the attendance module. | `attendance.rs` |
| 9 | Non-regular payments (bonus, arrears) | Taxed as regular monthly pay, with a warning on the result. The IRD's lump-sum APIT table is not built yet. | `calc.rs` |
| 10 | Negative net pay | Never hidden: recoveries are not reduced automatically. The result carries a warning for the payroll officer. | `calc.rs` |

## Statutory rates

The rate book holds the April 2025 rates (Y/A 2025/26, unchanged for 2026/27): EPF 8% employee and 12% employer, ETF 3%, APIT relief LKR 1,800,000 a year (150,000 a month), then 6% on the next 1,000,000, 18%, 24% and 30% on the next 500,000 each, and 36% above. Monthly APIT is computed by annualising the month's taxable pay, which matches the IRD's monthly shortcut formulas (for example taxable x 18% - 37,000). The Budget 2027 proposals for April 2027 are not law yet; when they are, add a new `StatutoryRates` entry with `effective_from` 2027-04.

These figures were checked against published 2026/27 APIT guides on 5 December 2026, and the Head of Finance should confirm them against the IRD's tables before the first live run (spec 4.7).
