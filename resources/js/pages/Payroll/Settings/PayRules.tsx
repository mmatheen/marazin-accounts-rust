import type { FormDataConvertible } from '@inertiajs/core';
import { Form } from '@inertiajs/react';
import { type ReactNode, useState } from 'react';

import {
    Button,
    Field,
    Modal,
    Panel,
    Select,
    Table,
    buttonClass,
    humanize,
    inputClass,
    secondaryButtonClass,
    unitCode,
} from '@/components/payroll/ui';
import SettingsTabs from '@/components/payroll/SettingsTabs';
import PayrollLayout from '@/layouts/PayrollLayout';
import type { Employee, Employment, PayPolicy, Unit } from '@/types/payroll';

interface Props {
    employees: Employee[];
    employments: Employment[];
    units: Unit[];
    policy: PayPolicy;
}

const weekdays = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];

const lateRules: Record<string, string> = {
    none: 'No deduction',
    per_minute_of_basic: 'Per minute, from basic',
    flat_per_minute: 'Flat rate per minute',
};

const otRules: Record<string, string> = {
    not_eligible: 'Not eligible',
    multiple_of_hourly: 'Multiple of hourly rate',
    fixed_hourly: 'Fixed hourly rate',
};

const hhmm = (value: string) => value.slice(0, 5);

function offDays(days: number[]): string {
    return days.length ? days.map((day) => weekdays[day - 1]).join(', ') : 'None';
}

export default function PayRules({ employees, employments, units, policy }: Props) {
    const [shiftFor, setShiftFor] = useState<Employee | null>(null);
    const [rulesFor, setRulesFor] = useState<Employment | null>(null);
    const name = (id: number) => employees.find((e) => e.id === id)?.full_name ?? `#${id}`;

    return (
        <PayrollLayout
            title="Payroll settings"
            description="Shifts decide late arrivals and overtime from the fingerprint punches; pay rules decide what they cost."
        >
            <SettingsTabs value="pay_rules" />
            <div className="grid gap-6">
                <Panel flush title="Shifts">
                    <Table head={['Person', 'Shift', 'Grace', 'Half day after', 'Overtime after', 'Days off', '']}>
                        {employees.map((employee) => (
                            <tr key={employee.id}>
                                <td>
                                    <div className="font-medium">{employee.full_name}</div>
                                    <div className="text-xs text-muted">{employee.employee_no}</div>
                                </td>
                                <td className="whitespace-nowrap">
                                    {hhmm(employee.shift_start)}–{hhmm(employee.shift_end)}
                                </td>
                                <td className="num">{employee.grace_minutes} min</td>
                                <td className="num">{employee.half_day_after_minutes} min</td>
                                <td className="num">{employee.ot_after_minutes} min</td>
                                <td>{offDays(employee.weekly_off_days)}</td>
                                <td className="text-right">
                                    <Button size="sm" onClick={() => setShiftFor(employee)}>
                                        Change
                                    </Button>
                                </td>
                            </tr>
                        ))}
                    </Table>
                </Panel>

                <Panel flush title="Late, overtime and no-pay rules">
                    <Table head={['Person', 'Unit', 'Late arrivals', 'Overtime', 'Hours a day', 'No-pay day', '']}>
                        {employments.map((employment) => (
                            <tr key={employment.id}>
                                <td className="font-medium">{name(employment.employee_id)}</td>
                                <td>{unitCode(units, employment.business_unit_id)}</td>
                                <td>
                                    {lateRules[employment.late_rule] ?? humanize(employment.late_rule)}
                                    {employment.late_rate && (
                                        <span className="text-muted"> · {employment.late_rate}</span>
                                    )}
                                </td>
                                <td>
                                    {otRules[employment.ot_rule] ?? humanize(employment.ot_rule)}
                                    {employment.ot_rate && <span className="text-muted"> · {employment.ot_rate}</span>}
                                </td>
                                <td className="num">{employment.hours_per_day}</td>
                                <td>
                                    {employment.no_pay_divisor === 'working_days'
                                        ? 'Working days in month'
                                        : `1/${employment.no_pay_divisor} of pay`}
                                </td>
                                <td className="text-right">
                                    <Button size="sm" onClick={() => setRulesFor(employment)}>
                                        Change
                                    </Button>
                                </td>
                            </tr>
                        ))}
                    </Table>
                </Panel>

                <Panel title="Company settings">
                    <dl className="grid gap-x-6 gap-y-3 text-sm sm:grid-cols-2">
                        <Setting
                            label="Staff paid by both units"
                            value={
                                policy.multi_unit_policy === 'per_unit'
                                    ? 'EPF and APIT worked out on each unit alone'
                                    : 'EPF and APIT worked out on combined pay, then split per unit'
                            }
                            env="PAYROLL_MULTI_UNIT_POLICY"
                        />
                        <Setting
                            label="Flag a payslip when net pay changes by"
                            value={`${policy.variance_threshold}%`}
                            env="PAYROLL_VARIANCE_THRESHOLD"
                        />
                        <Setting
                            label="Largest staff loan"
                            value={`${policy.loan_max_basic_multiple} × monthly basic, within ${policy.loan_max_instalments} instalments`}
                            env="PAYROLL_LOAN_MAX_BASIC_MULTIPLE, PAYROLL_LOAN_MAX_INSTALMENTS"
                        />
                        <Setting
                            label="Gratuity after"
                            value={`${policy.gratuity_min_years} completed years`}
                            env="PAYROLL_GRATUITY_MIN_YEARS"
                        />
                    </dl>
                    <p className="mt-4 text-[12px] text-faint">
                        These are set in the server's .env file and apply to the whole company.
                    </p>
                </Panel>
            </div>

            {shiftFor && <ShiftModal employee={shiftFor} onClose={() => setShiftFor(null)} />}
            {rulesFor && (
                <RulesModal employment={rulesFor} name={name(rulesFor.employee_id)} onClose={() => setRulesFor(null)} />
            )}
        </PayrollLayout>
    );
}

function Setting({ label, value, env }: { label: string; value: string; env: string }) {
    return (
        <div>
            <dt className="text-muted">{label}</dt>
            <dd className="font-medium">{value}</dd>
            <dd className="text-[12px] text-faint">{env}</dd>
        </div>
    );
}

function ShiftModal({ employee, onClose }: { employee: Employee; onClose: () => void }) {
    return (
        <ModalForm
            title={`Shift for ${employee.full_name}`}
            action={`/payroll/settings/pay-rules/employees/${employee.id}`}
            onClose={onClose}
            // With every box unticked the browser sends no days at all; send an empty list so the change saves.
            transform={(data) => ({ ...data, weekly_off_days: data.weekly_off_days ?? [] })}
        >
            {(errors) => (
                <>
                    <Field label="Starts" error={errors.shift_start}>
                        <input
                            name="shift_start"
                            type="time"
                            defaultValue={hhmm(employee.shift_start)}
                            className={inputClass}
                        />
                    </Field>
                    <Field label="Ends" error={errors.shift_end}>
                        <input
                            name="shift_end"
                            type="time"
                            defaultValue={hhmm(employee.shift_end)}
                            className={inputClass}
                        />
                    </Field>
                    <Field label="Grace (minutes)" hint="Late only after this" error={errors.grace_minutes}>
                        <input
                            name="grace_minutes"
                            type="number"
                            min={0}
                            defaultValue={employee.grace_minutes}
                            className={inputClass}
                        />
                    </Field>
                    <Field label="Half day after (minutes late)" error={errors.half_day_after_minutes}>
                        <input
                            name="half_day_after_minutes"
                            type="number"
                            min={0}
                            defaultValue={employee.half_day_after_minutes}
                            className={inputClass}
                        />
                    </Field>
                    <Field label="Overtime after (minutes past shift end)" error={errors.ot_after_minutes}>
                        <input
                            name="ot_after_minutes"
                            type="number"
                            min={0}
                            defaultValue={employee.ot_after_minutes}
                            className={inputClass}
                        />
                    </Field>
                    <fieldset className="sm:col-span-2">
                        <legend className="mb-1 text-[13px] font-medium">Days off</legend>
                        <div className="flex flex-wrap gap-3">
                            {weekdays.map((day, index) => (
                                <label key={day} className="inline-flex items-center gap-1.5 text-sm">
                                    <input
                                        type="checkbox"
                                        name="weekly_off_days[]"
                                        value={index + 1}
                                        defaultChecked={employee.weekly_off_days.includes(index + 1)}
                                        className="size-4 accent-[var(--unit)]"
                                    />
                                    {day}
                                </label>
                            ))}
                        </div>
                    </fieldset>
                </>
            )}
        </ModalForm>
    );
}

function RulesModal({ employment, name, onClose }: { employment: Employment; name: string; onClose: () => void }) {
    return (
        <ModalForm
            title={`Pay rules for ${name}`}
            action={`/payroll/settings/pay-rules/employments/${employment.id}`}
            onClose={onClose}
        >
            {(errors) => (
                <>
                    <Field label="Late arrivals" error={errors.late_rule}>
                        <Select name="late_rule" defaultValue={employment.late_rule}>
                            {Object.entries(lateRules).map(([value, label]) => (
                                <option key={value} value={value}>
                                    {label}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <Field label="Late rate" hint="Rupees a minute for a flat rate" error={errors.late_rate}>
                        <input
                            name="late_rate"
                            inputMode="decimal"
                            defaultValue={employment.late_rate ?? ''}
                            className={inputClass}
                        />
                    </Field>
                    <Field label="Overtime" error={errors.ot_rule}>
                        <Select name="ot_rule" defaultValue={employment.ot_rule}>
                            {Object.entries(otRules).map(([value, label]) => (
                                <option key={value} value={value}>
                                    {label}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <Field
                        label="Overtime rate"
                        hint="1.5 for time and a half, or rupees an hour"
                        error={errors.ot_rate}
                    >
                        <input
                            name="ot_rate"
                            inputMode="decimal"
                            defaultValue={employment.ot_rate ?? ''}
                            className={inputClass}
                        />
                    </Field>
                    <Field label="Hours a day" error={errors.hours_per_day}>
                        <input
                            name="hours_per_day"
                            inputMode="decimal"
                            defaultValue={employment.hours_per_day}
                            className={inputClass}
                        />
                    </Field>
                    <Field label="No-pay day" hint="30, or working_days" error={errors.no_pay_divisor}>
                        <input name="no_pay_divisor" defaultValue={employment.no_pay_divisor} className={inputClass} />
                    </Field>
                </>
            )}
        </ModalForm>
    );
}

function ModalForm({
    title,
    action,
    onClose,
    transform,
    children,
}: {
    title: string;
    action: string;
    onClose: () => void;
    transform?: (data: Record<string, FormDataConvertible>) => Record<string, FormDataConvertible>;
    children: (errors: Record<string, string | undefined>) => ReactNode;
}) {
    return (
        <Modal open onClose={onClose} title={title}>
            <Form
                action={action}
                method="patch"
                options={{ preserveScroll: true }}
                transform={transform}
                onSuccess={onClose}
                className="grid gap-3 sm:grid-cols-2"
            >
                {({ errors, processing }) => (
                    <>
                        {children(errors)}
                        <div className="flex justify-end gap-2 sm:col-span-2">
                            <button type="button" onClick={onClose} className={secondaryButtonClass}>
                                Cancel
                            </button>
                            <button type="submit" disabled={processing} className={buttonClass}>
                                Save
                            </button>
                        </div>
                    </>
                )}
            </Form>
        </Modal>
    );
}
