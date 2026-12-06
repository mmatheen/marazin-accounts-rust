import { Form } from '@inertiajs/react';
import { useState } from 'react';

import {
    Badge,
    Card,
    Cell,
    Field,
    PersonSelect,
    Table,
    buttonClass,
    formatMoney,
    formatMonth,
    humanize,
    inputClass,
    personName,
    secondaryButtonClass,
    unitCode,
} from '@/components/payroll/ui';
import { Stepper } from '@/components/ui';
import PayrollLayout from '@/layouts/PayrollLayout';
import type { PayrollRun, Payslip, Person, RunInput, SalaryComponent, Unit } from '@/types/payroll';

interface Props {
    run: PayrollRun & { payslips: Payslip[] };
    inputs: RunInput[];
    components: SalaryComponent[];
    people: Person[];
    units: Unit[];
}

const runSteps = ['Draft', 'Calculated', 'Approved', 'Locked', 'Payslips sent'] as const;

function runProgress(run: Props['run']): number {
    if (run.payslips.some((payslip) => payslip.delivery_status)) return 5;
    const reached: Record<string, number> = {
        draft: 1,
        rejected: 1,
        calculated: 2,
        pending_approval: 2,
        approved: 3,
        locked: 4,
    };
    return reached[run.status] ?? 0;
}

export default function RunShow({ run, inputs, components, people, units }: Props) {
    const editable = run.status === 'draft' || run.status === 'calculated' || run.status === 'rejected';
    const variable = components.filter((c) => c.is_active && (c.variability === 'variable' || run.kind !== 'regular'));
    const [open, setOpen] = useState<number | null>(null);

    return (
        <PayrollLayout
            title={`${formatMonth(run.period)} · ${humanize(run.kind)} run`}
            description={
                units.find((unit) => unit.id === run.business_unit_id)?.name ?? unitCode(units, run.business_unit_id)
            }
            back={{ href: '/payroll/runs', label: 'Payroll runs' }}
        >
            <Stepper steps={runSteps} done={runProgress(run)} />
            <Card
                title="Run"
                actions={
                    <>
                        <Badge value={run.status} />
                        {editable && (
                            <Form action={`/payroll/runs/${run.id}/calculation`} method="post">
                                {({ processing }) => (
                                    <button type="submit" disabled={processing} className={buttonClass}>
                                        {run.status === 'draft' ? 'Calculate' : 'Recalculate'}
                                    </button>
                                )}
                            </Form>
                        )}
                        {run.status === 'calculated' && (
                            <Form action={`/payroll/runs/${run.id}/submission`} method="post">
                                {({ processing }) => (
                                    <button type="submit" disabled={processing} className={buttonClass}>
                                        Submit for approval
                                    </button>
                                )}
                            </Form>
                        )}
                        {run.status === 'approved' && (
                            <Form action={`/payroll/runs/${run.id}/lock`} method="post">
                                {({ processing }) => (
                                    <button type="submit" disabled={processing} className={buttonClass}>
                                        Lock run
                                    </button>
                                )}
                            </Form>
                        )}
                        {run.status === 'locked' && (
                            <>
                                <Form action={`/payroll/runs/${run.id}/deliveries`} method="post">
                                    {({ processing }) => (
                                        <button type="submit" disabled={processing} className={buttonClass}>
                                            Send payslips
                                        </button>
                                    )}
                                </Form>
                                <a href={`/payroll/runs/${run.id}/bank-file`} className={secondaryButtonClass}>
                                    Bank file
                                </a>
                                <a href={`/payroll/runs/${run.id}/journal?format=csv`} className={secondaryButtonClass}>
                                    Zoho journal
                                </a>
                                <a
                                    href={`/payroll/reports/register?run=${run.id}&format=csv`}
                                    className={secondaryButtonClass}
                                >
                                    Register
                                </a>
                            </>
                        )}
                        {editable && (
                            <Form
                                action={`/payroll/runs/${run.id}`}
                                method="delete"
                                onBefore={() => window.confirm('Delete this run and its payslips?')}
                            >
                                <button type="submit" className="text-sm text-bad underline">
                                    Delete
                                </button>
                            </Form>
                        )}
                    </>
                }
            >
                <dl className="grid gap-4 text-sm md:grid-cols-5">
                    {[
                        ['People', String(run.headcount)],
                        ['Gross', formatMoney(run.gross_earnings)],
                        ['Deductions', formatMoney(run.total_deductions)],
                        ['Net pay', formatMoney(run.net_pay)],
                        ['Employer cost', formatMoney(run.employer_cost)],
                        ['EPF employee 8%', formatMoney(run.epf_employee)],
                        ['EPF employer 12%', formatMoney(run.epf_employer)],
                        ['ETF 3%', formatMoney(run.etf)],
                        ['APIT', formatMoney(run.apit)],
                        ['Attendance', `${run.attendance_from} to ${run.attendance_to}`],
                    ].map(([label, value]) => (
                        <div key={label}>
                            <dt className="text-xs text-muted">{label}</dt>
                            <dd className="tabular-nums text-ink">{value}</dd>
                        </div>
                    ))}
                </dl>
                <p className="mt-3 text-xs text-muted">
                    Pay date {run.pay_date}.
                    {run.kind !== 'regular' &&
                        run.kind !== 'final_settlement' &&
                        ' This run pays only the difference against what locked runs already paid this month.'}
                </p>
            </Card>

            <Card title={`Variable pay for this run (${inputs.length})`}>
                <Table
                    head={['Person', 'Component', 'Amount', 'Note', '']}
                    empty="No commission, OT hours or other inputs yet."
                >
                    {inputs.map((input) => (
                        <tr key={input.id}>
                            <Cell>{personName(people, input.employee_id)}</Cell>
                            <Cell>{input.component_code}</Cell>
                            <Cell right>{formatMoney(input.amount)}</Cell>
                            <Cell>{input.note}</Cell>
                            <Cell>
                                {editable && (
                                    <Form action={`/payroll/runs/${run.id}/inputs/${input.id}`} method="delete">
                                        <button type="submit" className="text-xs text-bad underline">
                                            Remove
                                        </button>
                                    </Form>
                                )}
                            </Cell>
                        </tr>
                    ))}
                </Table>
                {editable && (
                    <Form
                        action={`/payroll/runs/${run.id}/inputs`}
                        method="post"
                        resetOnSuccess
                        className="mt-4 grid gap-3 border-t border-rule pt-4 md:grid-cols-6"
                    >
                        {({ errors, processing }) => (
                            <>
                                <Field label="Person" error={errors.employee_id} className="md:col-span-2">
                                    <PersonSelect people={people} />
                                </Field>
                                <Field label="Component" error={errors.component_code}>
                                    <select
                                        name="component_code"
                                        className={inputClass}
                                        defaultValue={variable[0]?.code}
                                    >
                                        {variable.map((component) => (
                                            <option key={component.code} value={component.code}>
                                                {component.name}
                                            </option>
                                        ))}
                                    </select>
                                </Field>
                                <Field label="Amount (OT: hours)" error={errors.amount}>
                                    <input name="amount" inputMode="decimal" className={inputClass} />
                                </Field>
                                <Field label="Note" error={errors.note}>
                                    <input name="note" className={inputClass} />
                                </Field>
                                <div className="flex items-end">
                                    <button type="submit" disabled={processing} className={secondaryButtonClass}>
                                        Add
                                    </button>
                                </div>
                            </>
                        )}
                    </Form>
                )}
            </Card>

            <Card title={`Payslips (${run.payslips.length})`}>
                <Table
                    head={['Person', 'Gross', 'EPF 8%', 'APIT', 'Deductions', 'Net pay', 'Change', '']}
                    empty={run.status === 'draft' ? 'Calculate the run to see payslips.' : 'No payslips.'}
                >
                    {run.payslips.map((payslip) => {
                        const outliers = payslip.variance.filter((v) => v.outlier);
                        return [
                            <tr key={payslip.id} className={outliers.length ? 'bg-warn-soft/60' : ''}>
                                <Cell>
                                    <button
                                        type="button"
                                        onClick={() => setOpen(open === payslip.id ? null : payslip.id)}
                                        className="text-left font-medium text-[var(--unit)] hover:underline"
                                    >
                                        {personName(people, payslip.employee_id)}
                                    </button>
                                    {payslip.warnings.length > 0 && (
                                        <div className="text-xs text-warn">{payslip.warnings.length} warning(s)</div>
                                    )}
                                </Cell>
                                <Cell right>{formatMoney(payslip.gross_earnings)}</Cell>
                                <Cell right>{formatMoney(payslip.epf_employee)}</Cell>
                                <Cell right>{formatMoney(payslip.apit)}</Cell>
                                <Cell right>{formatMoney(payslip.total_deductions)}</Cell>
                                <Cell right>{formatMoney(payslip.net_pay)}</Cell>
                                <Cell>
                                    {outliers.map((v) => (
                                        <div key={v.field} className="text-xs text-warn">
                                            {humanize(v.field)} {Number(v.change) > 0 ? '+' : ''}
                                            {formatMoney(v.change)}
                                        </div>
                                    ))}
                                </Cell>
                                <Cell>
                                    {run.status === 'locked' && (
                                        <a href={`/payroll/payslips/${payslip.id}/pdf`} className="text-xs underline">
                                            PDF
                                        </a>
                                    )}
                                </Cell>
                            </tr>,
                            open === payslip.id && (
                                <tr key={`${payslip.id}-detail`}>
                                    <td colSpan={8} className="bg-sunken px-4 py-3">
                                        <PayslipDetail payslip={payslip} />
                                    </td>
                                </tr>
                            ),
                        ];
                    })}
                </Table>
            </Card>
        </PayrollLayout>
    );
}

function PayslipDetail({ payslip }: { payslip: Payslip }) {
    return (
        <div className="grid gap-6 text-sm md:grid-cols-3">
            <Lines title="Earnings" lines={payslip.earnings} />
            <Lines title="Deductions" lines={payslip.deductions} />
            <div>
                <h3 className="mb-1 text-xs font-semibold uppercase text-muted">Employer</h3>
                <div className="flex justify-between">
                    <span>EPF 12%</span>
                    <span className="tabular-nums">{formatMoney(payslip.epf_employer)}</span>
                </div>
                <div className="flex justify-between">
                    <span>ETF 3%</span>
                    <span className="tabular-nums">{formatMoney(payslip.etf)}</span>
                </div>
                {Number(payslip.no_pay_days) > 0 && (
                    <p className="mt-2 text-xs">No-pay days: {Number(payslip.no_pay_days)}</p>
                )}
                {payslip.warnings.map((warning) => (
                    <p key={warning} className="mt-2 text-xs text-warn">
                        {warning}
                    </p>
                ))}
                {payslip.delivery_status && (
                    <p className="mt-2 text-xs text-muted">Delivery: {payslip.delivery_status.replaceAll(',', ', ')}</p>
                )}
            </div>
        </div>
    );
}

function Lines({ title, lines }: { title: string; lines: { code: string; name: string; amount: string }[] }) {
    return (
        <div>
            <h3 className="mb-1 text-xs font-semibold uppercase text-muted">{title}</h3>
            {lines.map((line) => (
                <div key={line.code} className="flex justify-between">
                    <span>{line.name}</span>
                    <span className="tabular-nums">{formatMoney(line.amount)}</span>
                </div>
            ))}
        </div>
    );
}
