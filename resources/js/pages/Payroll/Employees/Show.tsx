import { Form, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import {
    Badge,
    Card,
    Cell,
    Field,
    Table,
    UnitSelect,
    buttonClass,
    formatMoney,
    humanize,
    inputClass,
    unitCode,
} from '@/components/payroll/ui';
import PayrollLayout from '@/layouts/PayrollLayout';
import type { Employee, Employment, LeaveBalance, SalaryComponent, StaffLoan, Unit } from '@/types/payroll';

interface Props {
    employee: Employee;
    employments: Employment[];
    balances: LeaveBalance[];
    loans: StaffLoan[];
    components: SalaryComponent[];
    units: Unit[];
}

function taxYear(): number {
    const today = new Date();
    return today.getMonth() >= 3 ? today.getFullYear() : today.getFullYear() - 1;
}

export default function EmployeeShow({ employee, employments, balances, loans, components, units }: Props) {
    const fixedEarnings = components.filter((c) => c.kind === 'earning' && c.variability === 'fixed' && c.is_active);

    return (
        <PayrollLayout
            title={employee.full_name}
            description={`${employee.employee_no} · ${employee.nic}`}
            back={{ href: '/payroll/employees', label: 'Employees' }}
        >
            <Card
                title="Details"
                actions={
                    <a
                        href={`/payroll/employees/${employee.id}/apit-certificate?year=${taxYear()}`}
                        className="text-sm text-ink underline"
                    >
                        APIT certificate {taxYear()}/{(taxYear() + 1) % 100}
                    </a>
                }
            >
                <dl className="grid gap-x-6 gap-y-2 text-sm md:grid-cols-4">
                    {[
                        ['NIC', employee.nic],
                        ['EPF no.', employee.epf_number],
                        ['Type', humanize(employee.employee_type)],
                        ['Joined', employee.joined_on],
                        ['Bank', [employee.bank_name, employee.branch_code].filter(Boolean).join(' · ')],
                        ['Account', employee.account_number],
                        ['Email', employee.email],
                        ['WhatsApp', employee.whatsapp_number],
                        ['Payslip by', humanize(employee.payslip_channel)],
                        ['Shift', `${employee.shift_start.slice(0, 5)}–${employee.shift_end.slice(0, 5)}`],
                        ['Fingerprint ID', employee.attendance_device_user_id],
                        ['Last working day', employee.last_working_day],
                    ].map(([label, value]) => (
                        <div key={label}>
                            <dt className="text-xs text-muted">{label}</dt>
                            <dd className="text-ink">{value || '—'}</dd>
                        </div>
                    ))}
                </dl>
            </Card>

            {employments.map((employment) => (
                <Card
                    key={employment.id}
                    title={`${unitCode(units, employment.business_unit_id)} · ${employment.designation}${
                        employment.department ? ` · ${employment.department}` : ''
                    }`}
                    actions={<span className="text-xs text-muted">From {employment.starts_on}</span>}
                >
                    <Table head={['Effective from', 'Pay', 'Reason', 'Status']} empty="No salary yet.">
                        {employment.revisions.map((revision) => (
                            <tr key={revision.id}>
                                <Cell>{revision.effective_from}</Cell>
                                <Cell>
                                    {revision.lines.map((line) => (
                                        <div key={line.component}>
                                            {line.component} {formatMoney(line.amount)}
                                        </div>
                                    ))}
                                </Cell>
                                <Cell>{revision.reason}</Cell>
                                <Cell>
                                    <Badge value={revision.status} />
                                    {revision.rejection_reason && (
                                        <div className="mt-1 text-xs text-bad">{revision.rejection_reason}</div>
                                    )}
                                </Cell>
                            </tr>
                        ))}
                    </Table>
                    <SalaryForm employmentId={employment.id} components={fixedEarnings} />
                </Card>
            ))}

            <Card title="Add an employment">
                <Form
                    action={`/payroll/employees/${employee.id}/employments`}
                    method="post"
                    resetOnSuccess
                    className="grid gap-4 md:grid-cols-5"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field label="Unit" error={errors.business_unit_id}>
                                <UnitSelect units={units} />
                            </Field>
                            <Field label="Designation" error={errors.designation}>
                                <input name="designation" className={inputClass} />
                            </Field>
                            <Field label="Department" error={errors.department}>
                                <input name="department" className={inputClass} />
                            </Field>
                            <Field label="Starts on" error={errors.starts_on}>
                                <input
                                    name="starts_on"
                                    type="date"
                                    className={inputClass}
                                    defaultValue={employee.joined_on}
                                />
                            </Field>
                            <Field label="Overtime" error={errors.ot_rule}>
                                <select name="ot_rule" className={inputClass} defaultValue="not_eligible">
                                    <option value="not_eligible">Not eligible</option>
                                    <option value="multiple_of_hourly">1.5 × hourly rate</option>
                                </select>
                            </Field>
                            <div className="md:col-span-5">
                                <button type="submit" disabled={processing} className={buttonClass}>
                                    Add employment
                                </button>
                            </div>
                        </>
                    )}
                </Form>
            </Card>

            <div className="grid gap-6 md:grid-cols-2">
                <Card title={`Leave ${new Date().getFullYear()}`}>
                    <Table head={['Type', 'Entitled', 'Taken', 'Left']}>
                        {balances.map((balance) => (
                            <tr key={balance.leave_type}>
                                <Cell>{balance.name}</Cell>
                                <Cell right>{Number(balance.entitlement)}</Cell>
                                <Cell right>{Number(balance.taken)}</Cell>
                                <Cell right>{Number(balance.available)}</Cell>
                            </tr>
                        ))}
                    </Table>
                </Card>
                <Card title="Loans and advances">
                    <Table head={['Kind', 'Amount', 'Balance', 'Status']} empty="None.">
                        {loans.map((loan) => (
                            <tr key={loan.id}>
                                <Cell>{humanize(loan.kind)}</Cell>
                                <Cell right>{formatMoney(loan.amount)}</Cell>
                                <Cell right>{formatMoney(loan.balance)}</Cell>
                                <Cell>
                                    <Badge value={loan.status} />
                                </Cell>
                            </tr>
                        ))}
                    </Table>
                </Card>
            </div>
        </PayrollLayout>
    );
}

function SalaryForm({ employmentId, components }: { employmentId: number; components: SalaryComponent[] }) {
    const { data, setData, transform, post, processing, errors, reset } = useForm({
        effective_from: '',
        reason: '',
        amounts: Object.fromEntries(components.map((c) => [c.code, ''])) as Record<string, string>,
    });

    transform(({ effective_from, reason, amounts }) => ({
        effective_from,
        reason,
        lines: Object.entries(amounts)
            .filter(([, amount]) => amount !== '')
            .map(([component, amount]) => ({ component, amount })),
    }));

    function submit(event: FormEvent) {
        event.preventDefault();
        post(`/payroll/employments/${employmentId}/salary-revisions`, { onSuccess: () => reset() });
    }

    const allErrors = errors as Record<string, string>;
    const linesError = Object.entries(allErrors).find(([key]) => key.startsWith('lines'))?.[1];

    return (
        <form onSubmit={submit} className="mt-4 grid gap-3 border-t border-rule pt-4 md:grid-cols-6">
            <Field label="New salary from" error={errors.effective_from}>
                <input
                    type="date"
                    value={data.effective_from}
                    onChange={(e) => setData('effective_from', e.target.value)}
                    className={inputClass}
                />
            </Field>
            {components.map((component) => (
                <Field key={component.code} label={component.name}>
                    <input
                        inputMode="decimal"
                        value={data.amounts[component.code]}
                        onChange={(e) => setData('amounts', { ...data.amounts, [component.code]: e.target.value })}
                        className={`${inputClass} text-right`}
                    />
                </Field>
            ))}
            <Field label="Reason" error={errors.reason} className="md:col-span-2">
                <input value={data.reason} onChange={(e) => setData('reason', e.target.value)} className={inputClass} />
            </Field>
            <div className="flex items-end gap-3 md:col-span-6">
                <button type="submit" disabled={processing} className={buttonClass}>
                    Save salary
                </button>
                {linesError && <span className="text-xs text-bad">{linesError}</span>}
                <span className="text-xs text-muted">Goes for approval where an approval rule applies.</span>
            </div>
        </form>
    );
}
