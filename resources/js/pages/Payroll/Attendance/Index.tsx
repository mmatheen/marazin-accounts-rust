import { Form, router } from '@inertiajs/react';
import { useMemo, useState } from 'react';

import {
    Badge,
    Button,
    Card,
    Checkbox,
    Field,
    FilterBar,
    Input,
    Modal,
    Panel,
    PersonSelect,
    Select,
    Table,
    Tabs,
    buttonClass,
    humanize,
    inputClass,
    personName,
    secondaryButtonClass,
} from '@/components/payroll/ui';
import PayrollLayout from '@/layouts/PayrollLayout';
import type { AttendanceDay, AttendanceImport, DayStatus, Person, UnmatchedDeviceId } from '@/types/payroll';

interface Props {
    exceptions: AttendanceDay[];
    imports: AttendanceImport[];
    unmatched: UnmatchedDeviceId[];
    people: Person[];
}

type Tab = 'exceptions' | 'import' | 'history';
type Kind = 'all' | 'late' | 'missed_punch' | 'absent' | 'half_day' | 'manual' | 'rejected';

const statuses: DayStatus[] = ['present', 'half_day', 'absent', 'leave', 'holiday', 'off'];

const kindLabels: Record<Kind, string> = {
    all: 'All',
    late: 'Late',
    missed_punch: 'Missing punch',
    absent: 'Absent',
    half_day: 'Half day',
    manual: 'Entered by hand',
    rejected: 'Rejected',
};

function kindOf(day: AttendanceDay): Kind {
    if (day.approval_status === 'rejected') return 'rejected';
    if (day.exception && day.exception in kindLabels) return day.exception as Kind;
    return 'manual';
}

/** A machine exception nobody has looked at yet; it can be accepted as recorded or corrected. */
const unsent = (day: AttendanceDay) => day.approval_status === 'pending' && day.approval_request_id === null;

const time = (value: string | null) => value?.slice(0, 5) ?? '—';

export default function AttendanceIndex({ exceptions, imports, unmatched, people }: Props) {
    const [tab, setTab] = useState<Tab>('exceptions');
    const counts = useMemo(() => {
        const result: Partial<Record<Kind, number>> = { all: exceptions.length };
        for (const day of exceptions) result[kindOf(day)] = (result[kindOf(day)] ?? 0) + 1;
        return result;
    }, [exceptions]);

    return (
        <PayrollLayout
            title="Attendance"
            description="Fingerprint imports become daily attendance. Clear every exception here before calculating payroll."
        >
            <Tabs
                value={tab}
                onChange={setTab}
                items={[
                    { value: 'exceptions', label: `Exceptions (${exceptions.length + unmatched.length})` },
                    { value: 'import', label: 'Import' },
                    { value: 'history', label: 'Import history' },
                ]}
            />
            {tab === 'exceptions' && (
                <div className="grid gap-6">
                    {unmatched.length > 0 && <UnmatchedIds unmatched={unmatched} people={people} />}
                    <Exceptions exceptions={exceptions} people={people} counts={counts} />
                </div>
            )}
            {tab === 'import' && <ImportTab people={people} />}
            {tab === 'history' && <History imports={imports} />}
        </PayrollLayout>
    );
}

function Exceptions({
    exceptions,
    people,
    counts,
}: {
    exceptions: AttendanceDay[];
    people: Person[];
    counts: Partial<Record<Kind, number>>;
}) {
    const [chosenKind, setKind] = useState<Kind>('all');
    // Once the last day of a kind is cleared its chip disappears, so fall back to showing everything.
    const kind = chosenKind !== 'all' && !counts[chosenKind] ? 'all' : chosenKind;
    const [selected, setSelected] = useState<number[]>([]);
    const [accepting, setAccepting] = useState(false);
    const [correcting, setCorrecting] = useState<AttendanceDay | null>(null);
    const shown = exceptions.filter((day) => kind === 'all' || kindOf(day) === kind);
    const selectable = shown.filter(unsent);
    const allSelected = selectable.length > 0 && selectable.every((day) => selected.includes(day.id));
    const toggle = (id: number) =>
        setSelected((current) => (current.includes(id) ? current.filter((v) => v !== id) : [...current, id]));

    return (
        <Panel
            flush
            title="Days to clear before payroll"
            actions={
                <Button variant="primary" size="sm" disabled={selected.length === 0} onClick={() => setAccepting(true)}>
                    Accept {selected.length || ''} as recorded
                </Button>
            }
        >
            <FilterBar count={`${shown.length} days`}>
                <div className="flex flex-wrap gap-1.5">
                    {(Object.keys(kindLabels) as Kind[])
                        .filter((value) => value === 'all' || counts[value])
                        .map((value) => (
                            <button
                                key={value}
                                type="button"
                                onClick={() => {
                                    setKind(value);
                                    setSelected([]);
                                }}
                                className={
                                    kind === value
                                        ? 'rounded-full bg-[var(--unit)] px-3 py-1 text-[13px] text-white'
                                        : 'rounded-full border border-rule px-3 py-1 text-[13px] text-muted hover:text-ink'
                                }
                            >
                                {kindLabels[value]} {counts[value] ?? 0}
                            </button>
                        ))}
                </div>
            </FilterBar>
            <Table>
                <thead>
                    <tr>
                        <th className="w-8">
                            <Checkbox
                                aria-label="Select all"
                                checked={allSelected}
                                disabled={selectable.length === 0}
                                onChange={() => setSelected(allSelected ? [] : selectable.map((day) => day.id))}
                            />
                        </th>
                        <th>Person</th>
                        <th>Date</th>
                        <th>Found</th>
                        <th>In · out</th>
                        <th>State</th>
                        <th />
                    </tr>
                </thead>
                <tbody>
                    {shown.length === 0 && (
                        <tr>
                            <td colSpan={7} className="py-8 text-center text-muted">
                                No exceptions. Every imported day is approved.
                            </td>
                        </tr>
                    )}
                    {shown.map((day) => (
                        <tr key={day.id}>
                            <td>
                                {unsent(day) && (
                                    <Checkbox
                                        aria-label="Select day"
                                        checked={selected.includes(day.id)}
                                        onChange={() => toggle(day.id)}
                                    />
                                )}
                            </td>
                            <td>{personName(people, day.employee_id)}</td>
                            <td className="whitespace-nowrap">{day.date}</td>
                            <td>
                                {kindLabels[kindOf(day)]}
                                {day.late_minutes > 0 && (
                                    <span className="text-muted"> · {day.late_minutes} min late</span>
                                )}
                                {day.rejection_reason && (
                                    <div className="mt-1 text-xs text-bad">Rejected: {day.rejection_reason}</div>
                                )}
                                {day.reason && !day.rejection_reason && (
                                    <div className="mt-1 text-xs text-muted">{day.reason}</div>
                                )}
                            </td>
                            <td className="whitespace-nowrap">
                                {time(day.first_in)} · {time(day.last_out)}
                            </td>
                            <td>
                                {unsent(day) ? (
                                    <Badge tone="warn">To review</Badge>
                                ) : (
                                    <Badge
                                        value={
                                            day.approval_status === 'pending'
                                                ? 'awaiting approval'
                                                : day.approval_status
                                        }
                                    />
                                )}
                            </td>
                            <td className="text-right">
                                <Button size="sm" onClick={() => setCorrecting(day)}>
                                    Correct
                                </Button>
                            </td>
                        </tr>
                    ))}
                </tbody>
            </Table>
            {accepting && (
                <AcceptModal
                    dayIds={selected}
                    onClose={() => setAccepting(false)}
                    onDone={() => {
                        setAccepting(false);
                        setSelected([]);
                    }}
                />
            )}
            {correcting && <CorrectionModal day={correcting} people={people} onClose={() => setCorrecting(null)} />}
        </Panel>
    );
}

function AcceptModal({ dayIds, onClose, onDone }: { dayIds: number[]; onClose: () => void; onDone: () => void }) {
    const [reason, setReason] = useState('');
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);
    const save = () =>
        router.post(
            '/payroll/attendance-confirmations',
            { day_ids: dayIds, reason },
            {
                preserveScroll: true,
                onStart: () => setProcessing(true),
                onFinish: () => setProcessing(false),
                onError: setErrors,
                onSuccess: onDone,
            },
        );
    return (
        <Modal
            open
            onClose={onClose}
            title={`Accept ${dayIds.length} days as recorded`}
            footer={
                <>
                    <Button onClick={onClose}>Cancel</Button>
                    <Button variant="primary" disabled={processing} onClick={save}>
                        Send for approval
                    </Button>
                </>
            }
        >
            <p className="mb-3 text-sm text-muted">
                The days keep the times the machine recorded, so late minutes are deducted as usual. Each is sent for
                approval with this reason.
            </p>
            <Field label="Reason" error={errors.reason ?? errors.day_ids}>
                <Input
                    value={reason}
                    onChange={(event) => setReason(event.target.value)}
                    placeholder="Checked against the gate register"
                />
            </Field>
        </Modal>
    );
}

function CorrectionModal({ day, people, onClose }: { day: AttendanceDay; people: Person[]; onClose: () => void }) {
    return (
        <Modal open onClose={onClose} title={`Correct ${personName(people, day.employee_id)} on ${day.date}`}>
            <Form
                action={`/payroll/attendance-days/${day.id}`}
                method="patch"
                options={{ preserveScroll: true }}
                onSuccess={onClose}
                className="grid gap-3 sm:grid-cols-2"
            >
                {({ errors, processing }) => (
                    <>
                        <Field label="Status" error={errors.status}>
                            <StatusSelect value={day.status} />
                        </Field>
                        <Field label="Late minutes" error={errors.late_minutes}>
                            <input
                                name="late_minutes"
                                type="number"
                                min={0}
                                defaultValue={day.late_minutes}
                                className={inputClass}
                            />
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
                        <Field label="Reason" error={errors.reason} className="sm:col-span-2">
                            <input name="reason" defaultValue={day.reason ?? ''} className={inputClass} />
                        </Field>
                        <div className="flex justify-end gap-2 sm:col-span-2">
                            <button type="button" onClick={onClose} className={secondaryButtonClass}>
                                Cancel
                            </button>
                            <button type="submit" disabled={processing} className={buttonClass}>
                                Send for approval
                            </button>
                        </div>
                    </>
                )}
            </Form>
        </Modal>
    );
}

function UnmatchedIds({ unmatched, people }: { unmatched: UnmatchedDeviceId[]; people: Person[] }) {
    return (
        <Panel flush title={`Fingerprint IDs with no employee (${unmatched.length})`}>
            <p className="border-b border-rule px-4 py-3 text-sm text-muted">
                These IDs punched in, but nobody has them, so their attendance doesn't reach payroll. Link each to the
                right person to build their days.
            </p>
            <Table head={['Fingerprint ID', 'Punches', 'Seen', 'Link to']}>
                {unmatched.map((id) => (
                    <tr key={id.device_user_id}>
                        <td className="font-medium">{id.device_user_id}</td>
                        <td className="num">{id.punch_count}</td>
                        <td className="whitespace-nowrap">
                            {id.first_punch === id.last_punch
                                ? id.first_punch
                                : `${id.first_punch} to ${id.last_punch}`}
                        </td>
                        <td>
                            <Form
                                action="/payroll/device-id-links"
                                method="post"
                                options={{ preserveScroll: true }}
                                className="flex flex-wrap items-start gap-2"
                            >
                                {({ errors, processing }) => (
                                    <>
                                        <input type="hidden" name="device_user_id" value={id.device_user_id} />
                                        <div className="min-w-56">
                                            <PersonSelect people={people} />
                                            {(errors.employee_id || errors.device_user_id) && (
                                                <p className="mt-1 text-[12px] text-bad">
                                                    {errors.employee_id ?? errors.device_user_id}
                                                </p>
                                            )}
                                        </div>
                                        <button type="submit" disabled={processing} className={secondaryButtonClass}>
                                            Link
                                        </button>
                                    </>
                                )}
                            </Form>
                        </td>
                    </tr>
                ))}
            </Table>
        </Panel>
    );
}

function ImportTab({ people }: { people: Person[] }) {
    return (
        <div className="grid gap-6">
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
        </div>
    );
}

function History({ imports }: { imports: AttendanceImport[] }) {
    return (
        <Panel flush>
            <Table head={['File', 'Format', 'Punches', 'Unknown fingerprint IDs', 'Imported']} empty="No imports yet.">
                {imports.map((item) => (
                    <tr key={item.id}>
                        <td>{item.file_name}</td>
                        <td>{item.format}</td>
                        <td className="num">{item.punch_count}</td>
                        <td>{item.unmapped_device_ids.join(', ') || '—'}</td>
                        <td>{item.created_at?.slice(0, 16).replace('T', ' ') ?? ''}</td>
                    </tr>
                ))}
            </Table>
        </Panel>
    );
}

function StatusSelect({ value = 'present' }: { value?: DayStatus }) {
    return (
        <Select name="status" defaultValue={value}>
            {statuses.map((status) => (
                <option key={status} value={status}>
                    {humanize(status)}
                </option>
            ))}
        </Select>
    );
}
