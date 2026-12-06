import { Form } from '@inertiajs/react';

import {
    Badge,
    Card,
    Cell,
    Field,
    PersonSelect,
    Table,
    buttonClass,
    humanize,
    inputClass,
    personName,
    secondaryButtonClass,
} from '@/components/payroll/ui';
import PayrollLayout from '@/layouts/PayrollLayout';
import type { AttendanceDay, AttendanceImport, DayStatus, Person } from '@/types/payroll';

interface Props {
    exceptions: AttendanceDay[];
    imports: AttendanceImport[];
    people: Person[];
}

const statuses: DayStatus[] = ['present', 'half_day', 'absent', 'leave', 'holiday', 'off'];

export default function AttendanceIndex({ exceptions, imports, people }: Props) {
    return (
        <PayrollLayout
            title="Attendance"
            description="Daily attendance by employee: fingerprint imports, manual corrections and the month build that feeds payroll."
        >
            <div className="grid gap-6 md:grid-cols-2">
                <Card title="Import the fingerprint file">
                    <Form action="/payroll/attendance-imports" method="post" resetOnSuccess className="space-y-3">
                        {({ errors, processing }) => (
                            <>
                                <Field label="USB export (attlog .dat, .txt or .csv)" error={errors.file}>
                                    <input name="file" type="file" accept=".dat,.txt,.csv" className="text-sm" />
                                </Field>
                                <button type="submit" disabled={processing} className={buttonClass}>
                                    Import
                                </button>
                            </>
                        )}
                    </Form>
                </Card>
                <Card title="Rebuild days from punches">
                    <Form action="/payroll/attendance-builds" method="post" className="grid gap-3 md:grid-cols-3">
                        {({ errors, processing }) => (
                            <>
                                <Field label="From" error={errors.from}>
                                    <input name="from" type="date" className={inputClass} />
                                </Field>
                                <Field label="To" error={errors.to}>
                                    <input name="to" type="date" className={inputClass} />
                                </Field>
                                <div className="flex items-end">
                                    <button type="submit" disabled={processing} className={secondaryButtonClass}>
                                        Rebuild
                                    </button>
                                </div>
                                <p className="text-xs text-muted md:col-span-3">
                                    Use after changing holidays, shifts or approved leave. Days corrected by hand are
                                    kept.
                                </p>
                            </>
                        )}
                    </Form>
                </Card>
            </div>

            <Card title={`Exceptions to clear before payroll (${exceptions.length})`}>
                <Table
                    head={['Person', 'Date', 'Found', 'Correction']}
                    empty="No exceptions. Every day in the imported window is approved."
                >
                    {exceptions.map((day) => (
                        <tr key={day.id}>
                            <Cell>{personName(people, day.employee_id)}</Cell>
                            <Cell>{day.date}</Cell>
                            <Cell>
                                <div className="flex items-center gap-2">
                                    <Badge value={day.approval_status} />
                                    <span>{humanize(day.exception ?? day.status)}</span>
                                </div>
                                <div className="mt-1 text-xs text-muted">
                                    In {day.first_in?.slice(0, 5) ?? '—'} · Out {day.last_out?.slice(0, 5) ?? '—'}
                                    {day.late_minutes > 0 && ` · ${day.late_minutes} min late`}
                                </div>
                                {day.rejection_reason && (
                                    <div className="mt-1 text-xs text-bad">Rejected: {day.rejection_reason}</div>
                                )}
                            </Cell>
                            <Cell>
                                <CorrectionForm day={day} />
                            </Cell>
                        </tr>
                    ))}
                </Table>
            </Card>

            <Card title="Enter a day by hand">
                <p className="mb-3 text-sm text-muted">
                    For a day the machine missed. It is sent for approval like a correction.
                </p>
                <Form
                    action="/payroll/attendance-days"
                    method="post"
                    resetOnSuccess
                    className="grid gap-3 md:grid-cols-6"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field label="Person" error={errors.employee_id} className="md:col-span-2">
                                <PersonSelect people={people} />
                            </Field>
                            <Field label="Date" error={errors.date}>
                                <input name="date" type="date" className={inputClass} />
                            </Field>
                            <Field label="Status" error={errors.status}>
                                <StatusSelect />
                            </Field>
                            <Field label="Reason" error={errors.reason} className="md:col-span-2">
                                <input name="reason" className={inputClass} />
                            </Field>
                            <div>
                                <button type="submit" disabled={processing} className={buttonClass}>
                                    Save day
                                </button>
                            </div>
                        </>
                    )}
                </Form>
            </Card>

            <Card title="Recent imports">
                <Table head={['File', 'Format', 'Punches', 'Unknown device IDs', 'Imported']}>
                    {imports.map((item) => (
                        <tr key={item.id}>
                            <Cell>{item.file_name}</Cell>
                            <Cell>{item.format}</Cell>
                            <Cell right>{item.punch_count}</Cell>
                            <Cell>{item.unmapped_device_ids.join(', ') || '—'}</Cell>
                            <Cell>{item.created_at?.slice(0, 16).replace('T', ' ') ?? ''}</Cell>
                        </tr>
                    ))}
                </Table>
            </Card>
        </PayrollLayout>
    );
}

function StatusSelect({ value = 'present' }: { value?: DayStatus }) {
    return (
        <select name="status" className={inputClass} defaultValue={value}>
            {statuses.map((status) => (
                <option key={status} value={status}>
                    {humanize(status)}
                </option>
            ))}
        </select>
    );
}

function CorrectionForm({ day }: { day: AttendanceDay }) {
    return (
        <Form
            action={`/payroll/attendance-days/${day.id}`}
            method="patch"
            className="grid min-w-[36rem] grid-cols-6 items-end gap-2"
        >
            {({ errors, processing }) => (
                <>
                    <Field label="Status" error={errors.status}>
                        <StatusSelect value={day.status} />
                    </Field>
                    <Field label="In" error={errors.first_in}>
                        <input
                            name="first_in"
                            type="time"
                            step="1"
                            defaultValue={day.first_in ?? ''}
                            className={inputClass}
                        />
                    </Field>
                    <Field label="Out" error={errors.last_out}>
                        <input
                            name="last_out"
                            type="time"
                            step="1"
                            defaultValue={day.last_out ?? ''}
                            className={inputClass}
                        />
                    </Field>
                    <Field label="Late min" error={errors.late_minutes}>
                        <input
                            name="late_minutes"
                            type="number"
                            min={0}
                            defaultValue={day.late_minutes}
                            className={inputClass}
                        />
                    </Field>
                    <Field label="Reason" error={errors.reason}>
                        <input name="reason" defaultValue={day.reason ?? ''} className={inputClass} />
                    </Field>
                    <button type="submit" disabled={processing} className={secondaryButtonClass}>
                        Save
                    </button>
                </>
            )}
        </Form>
    );
}
