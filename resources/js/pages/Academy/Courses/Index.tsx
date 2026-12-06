import { Form, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import { useState } from 'react';

import {
    Button,
    Cell,
    Empty,
    Field,
    Input,
    Modal,
    ModalFooter,
    Money,
    NameCell,
    PageHeader,
    Panel,
    Row,
    Select,
    Table,
    Tabs,
    formatDate,
    plural,
    useTab,
} from '@/components/academy/ui';
import { convert } from '@/components/academy/forms';
import AcademyLayout from '@/layouts/AcademyLayout';
import type { Batch, Choice, Course, FeeKind } from '@/types/academy';

interface Props {
    courses: Course[];
    batches: Batch[];
    locations: Choice[];
}

const tabs = ['batches', 'courses'] as const;

const feeKinds: [FeeKind, string][] = [
    ['course', 'Course fee'],
    ['registration', 'Registration'],
    ['exam', 'Exam'],
    ['certificate', 'Certificate'],
    ['materials', 'Materials'],
];

export default function CoursesIndex({ courses, batches, locations }: Props) {
    const [tab, setTab] = useTab(tabs, 'batches');
    const [adding, setAdding] = useState<'batch' | 'course' | null>(null);
    const course = (id: number) => courses.find((c) => c.id === id);
    const total = (c: Course) => c.fees.reduce((sum, fee) => sum + fee.amount_cents, 0);

    return (
        <AcademyLayout title="Courses and batches">
            <PageHeader
                title="Courses and batches"
                description="Courses set the fees and payment plan; each batch runs a course at a location and spreads its revenue over its months."
                actions={
                    <>
                        <Button onClick={() => setAdding('course')}>Add course</Button>
                        <Button variant="primary" onClick={() => setAdding('batch')} disabled={courses.length === 0}>
                            Add batch
                        </Button>
                    </>
                }
            />

            <Tabs
                current={tab}
                onChange={setTab}
                tabs={[
                    { id: 'batches', label: 'Batches', count: batches.length },
                    { id: 'courses', label: 'Courses', count: courses.length },
                ]}
            />

            {tab === 'batches' && (
                <Panel flush>
                    {batches.length === 0 ? (
                        <Empty title="No batches yet" hint="Add a course first, then a batch that runs it." />
                    ) : (
                        <Table
                            head={[
                                'Batch',
                                'Course',
                                'Location',
                                'Starts',
                                'Ends',
                                { label: 'Revenue months', num: true },
                            ]}
                        >
                            {batches.map((batch) => (
                                <Row key={batch.id}>
                                    <NameCell href={`/academy/batches/${batch.id}`} name={batch.code} />
                                    <Cell>{course(batch.course_id)?.name ?? '—'}</Cell>
                                    <Cell>{locations.find((l) => l.id === batch.location_id)?.name ?? '—'}</Cell>
                                    <Cell>{formatDate(batch.starts_on)}</Cell>
                                    <Cell>{formatDate(batch.ends_on)}</Cell>
                                    <Cell num>{batch.revenue_months}</Cell>
                                </Row>
                            ))}
                        </Table>
                    )}
                </Panel>
            )}

            {tab === 'courses' && (
                <Panel flush>
                    {courses.length === 0 ? (
                        <Empty title="No courses yet" hint="Add a course with its fees and default payment plan." />
                    ) : (
                        <Table head={['Course', 'Months', 'Fees', 'Plan', { label: 'Total fee', num: true }]}>
                            {courses.map((c) => (
                                <Row key={c.id}>
                                    <Cell>
                                        <div className="font-medium text-ink">{c.name}</div>
                                        <div className="text-xs text-muted">{c.code}</div>
                                    </Cell>
                                    <Cell>{c.duration_months}</Cell>
                                    <Cell>
                                        {c.fees.map((fee, index) => (
                                            <div key={index}>
                                                {fee.label}: <Money cents={fee.amount_cents} />
                                                {fee.pass_through && (
                                                    <span className="text-xs text-muted"> (awarding body)</span>
                                                )}
                                            </div>
                                        ))}
                                    </Cell>
                                    <Cell>
                                        {plural(c.default_plan.length, 'instalment')}
                                        <div className="text-xs text-muted">
                                            First <Money cents={c.default_plan[0]?.amount_cents} />
                                        </div>
                                    </Cell>
                                    <Cell num>
                                        <Money cents={total(c)} />
                                    </Cell>
                                </Row>
                            ))}
                        </Table>
                    )}
                </Panel>
            )}

            <Modal open={adding === 'batch'} onClose={() => setAdding(null)} title="Add batch">
                <Form
                    action="/academy/batches"
                    method="post"
                    transform={convert({ ints: ['course_id', 'location_id', 'revenue_months'] })}
                    onSuccess={() => setAdding(null)}
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="grid gap-4 sm:grid-cols-2">
                                <Field label="Course" error={errors.course_id}>
                                    <Select name="course_id" defaultValue="">
                                        <option value="" disabled>
                                            Choose a course
                                        </option>
                                        {courses.map((c) => (
                                            <option key={c.id} value={c.id}>
                                                {c.code} · {c.name}
                                            </option>
                                        ))}
                                    </Select>
                                </Field>
                                <Field label="Batch code" hint="e.g. HND-SE-2027-01" error={errors.code}>
                                    <Input name="code" />
                                </Field>
                                <Field label="Location" error={errors.location_id}>
                                    <Select name="location_id" defaultValue={locations[0]?.id}>
                                        {locations.map((location) => (
                                            <option key={location.id} value={location.id}>
                                                {location.name}
                                            </option>
                                        ))}
                                    </Select>
                                </Field>
                                <Field
                                    label="Revenue months"
                                    hint="Leave blank to use the course length."
                                    error={errors.revenue_months}
                                >
                                    <Input name="revenue_months" inputMode="numeric" />
                                </Field>
                                <Field label="Starts on" error={errors.starts_on}>
                                    <Input name="starts_on" type="date" />
                                </Field>
                                <Field label="Ends on" error={errors.ends_on}>
                                    <Input name="ends_on" type="date" />
                                </Field>
                            </div>
                            <ModalFooter>
                                <Button onClick={() => setAdding(null)}>Cancel</Button>
                                <Button type="submit" variant="primary" disabled={processing}>
                                    Add batch
                                </Button>
                            </ModalFooter>
                        </>
                    )}
                </Form>
            </Modal>

            <Modal open={adding === 'course'} onClose={() => setAdding(null)} title="Add course" wide>
                <CourseForm onDone={() => setAdding(null)} />
            </Modal>
        </AcademyLayout>
    );
}

interface FeeRow {
    kind: FeeKind;
    label: string;
    amount: string;
    pass_through: boolean;
}

interface StepRow {
    amount: string;
    months_after_start: string;
}

const toCents = (amount: string) => Math.round(Number(amount.replaceAll(',', '') || 0) * 100);

function CourseForm({ onDone }: { onDone: () => void }) {
    const form = useForm({
        code: '',
        name: '',
        duration_months: '12',
        fees: [{ kind: 'course', label: 'Course fee', amount: '', pass_through: false }] as FeeRow[],
        default_plan: [{ amount: '', months_after_start: '0' }] as StepRow[],
    });
    const { data, setData, errors, processing } = form;
    const feeTotal = data.fees.reduce((sum, fee) => sum + toCents(fee.amount), 0);
    const planTotal = data.default_plan.reduce((sum, step) => sum + toCents(step.amount), 0);
    const error = (key: string) => (errors as Record<string, string | undefined>)[key];

    const setFee = (index: number, patch: Partial<FeeRow>) =>
        setData(
            'fees',
            data.fees.map((fee, i) => (i === index ? { ...fee, ...patch } : fee)),
        );
    const setStep = (index: number, patch: Partial<StepRow>) =>
        setData(
            'default_plan',
            data.default_plan.map((step, i) => (i === index ? { ...step, ...patch } : step)),
        );

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.transform((d) => ({
            code: d.code,
            name: d.name,
            duration_months: Number(d.duration_months),
            fees: d.fees.map((fee) => ({
                kind: fee.kind,
                label: fee.label,
                amount_cents: toCents(fee.amount),
                pass_through: fee.pass_through,
            })),
            default_plan: d.default_plan.map((step) => ({
                amount_cents: toCents(step.amount),
                months_after_start: Number(step.months_after_start),
            })),
        }));
        form.post('/academy/courses', { onSuccess: onDone });
    };

    return (
        <form onSubmit={submit} className="space-y-5">
            <div className="grid gap-4 sm:grid-cols-3">
                <Field label="Code" error={errors.code}>
                    <Input value={data.code} onChange={(e) => setData('code', e.target.value)} />
                </Field>
                <Field label="Name" error={errors.name} className="sm:col-span-2">
                    <Input value={data.name} onChange={(e) => setData('name', e.target.value)} />
                </Field>
                <Field label="Length (months)" error={errors.duration_months}>
                    <Input
                        inputMode="numeric"
                        value={data.duration_months}
                        onChange={(e) => setData('duration_months', e.target.value)}
                    />
                </Field>
            </div>

            <fieldset className="space-y-2">
                <legend className="mb-1 text-sm font-medium text-ink">Fees</legend>
                {data.fees.map((fee, index) => (
                    <div key={index} className="grid items-end gap-2 sm:grid-cols-[10rem_1fr_8rem_auto_auto]">
                        <Select
                            value={fee.kind}
                            onChange={(e) => setFee(index, { kind: e.target.value as FeeKind })}
                            aria-label="Kind"
                        >
                            {feeKinds.map(([value, label]) => (
                                <option key={value} value={value}>
                                    {label}
                                </option>
                            ))}
                        </Select>
                        <Input
                            value={fee.label}
                            onChange={(e) => setFee(index, { label: e.target.value })}
                            aria-label="Label"
                        />
                        <Input
                            inputMode="decimal"
                            value={fee.amount}
                            onChange={(e) => setFee(index, { amount: e.target.value })}
                            aria-label="Amount (LKR)"
                            placeholder="LKR"
                        />
                        <label className="flex items-center gap-1.5 text-xs text-muted">
                            <input
                                type="checkbox"
                                checked={fee.pass_through}
                                onChange={(e) => setFee(index, { pass_through: e.target.checked })}
                            />
                            Awarding body
                        </label>
                        <Button
                            variant="ghost"
                            size="sm"
                            onClick={() =>
                                setData(
                                    'fees',
                                    data.fees.filter((_, i) => i !== index),
                                )
                            }
                            disabled={data.fees.length === 1}
                        >
                            Remove
                        </Button>
                    </div>
                ))}
                <Button
                    size="sm"
                    onClick={() =>
                        setData('fees', [
                            ...data.fees,
                            { kind: 'registration', label: '', amount: '', pass_through: true },
                        ])
                    }
                >
                    Add fee
                </Button>
                {error('fees') && <p className="text-xs text-bad">{error('fees')}</p>}
            </fieldset>

            <fieldset className="space-y-2">
                <legend className="mb-1 text-sm font-medium text-ink">Default payment plan</legend>
                {data.default_plan.map((step, index) => (
                    <div key={index} className="grid items-end gap-2 sm:grid-cols-[8rem_1fr_auto]">
                        <Input
                            inputMode="decimal"
                            value={step.amount}
                            onChange={(e) => setStep(index, { amount: e.target.value })}
                            aria-label="Amount (LKR)"
                            placeholder="LKR"
                        />
                        <label className="flex items-center gap-2 text-sm text-muted">
                            due
                            <Input
                                className="w-20"
                                inputMode="numeric"
                                value={step.months_after_start}
                                onChange={(e) => setStep(index, { months_after_start: e.target.value })}
                                aria-label="Months after start"
                            />
                            months after the batch starts
                        </label>
                        <Button
                            variant="ghost"
                            size="sm"
                            onClick={() =>
                                setData(
                                    'default_plan',
                                    data.default_plan.filter((_, i) => i !== index),
                                )
                            }
                            disabled={data.default_plan.length === 1}
                        >
                            Remove
                        </Button>
                    </div>
                ))}
                <Button
                    size="sm"
                    onClick={() =>
                        setData('default_plan', [
                            ...data.default_plan,
                            { amount: '', months_after_start: String(data.default_plan.length) },
                        ])
                    }
                >
                    Add instalment
                </Button>
                <p className={`text-xs ${planTotal === feeTotal ? 'text-muted' : 'text-warn'}`}>
                    Plan adds up to <Money cents={planTotal} /> of <Money cents={feeTotal} />.
                </p>
                {error('default_plan') && <p className="text-xs text-bad">{error('default_plan')}</p>}
            </fieldset>

            <ModalFooter>
                <Button onClick={onDone}>Cancel</Button>
                <Button type="submit" variant="primary" disabled={processing}>
                    Add course
                </Button>
            </ModalFooter>
        </form>
    );
}
