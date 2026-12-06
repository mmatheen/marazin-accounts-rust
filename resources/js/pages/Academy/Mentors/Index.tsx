import { Form } from '@inertiajs/react';
import { useState } from 'react';

import {
    Badge,
    Button,
    Cell,
    Empty,
    Field,
    Input,
    Modal,
    ModalFooter,
    Money,
    PageHeader,
    Panel,
    Row,
    Select,
    Table,
    humanize,
} from '@/components/academy/kit';
import { convert } from '@/components/academy/forms';
import AcademyLayout from '@/layouts/AcademyLayout';
import type { BatchChoice, Choice, Mentor, MentorAssignment, PaymentModel } from '@/types/academy';

interface Props {
    mentors: Mentor[];
    assignments: MentorAssignment[];
    batches: BatchChoice[];
    employees: Choice[];
}

const models: [PaymentModel, string, string][] = [
    ['revenue_share', 'Revenue share', 'A percentage of what the batch collects, less refunds'],
    ['fixed', 'Fixed fee', 'A set amount for the batch'],
    ['hourly', 'Hourly', 'Approved timesheet hours at an hourly rate'],
    ['per_head', 'Per student', 'An amount for each student enrolled'],
];

function terms(assignment: MentorAssignment): string {
    switch (assignment.model) {
        case 'revenue_share':
            return `${assignment.rate_bps / 100}% of net collections`;
        case 'hourly':
            return `${(assignment.amount_cents / 100).toLocaleString('en-LK')} an hour`;
        case 'per_head':
            return `${(assignment.amount_cents / 100).toLocaleString('en-LK')} per student`;
        default:
            return 'Fixed fee';
    }
}

export default function MentorsIndex({ mentors, assignments, batches, employees }: Props) {
    const [dialog, setDialog] = useState<'mentor' | 'assign' | null>(null);
    const [kind, setKind] = useState<'contract' | 'staff'>('contract');
    const [model, setModel] = useState<PaymentModel>('revenue_share');
    const close = () => setDialog(null);
    const batchCode = (id: number) => batches.find((b) => b.id === id)?.code ?? `#${id}`;
    const mentorName = (id: number) => mentors.find((m) => m.id === id)?.name ?? `#${id}`;

    return (
        <AcademyLayout title="Mentors">
            <PageHeader
                title="Mentors"
                description="Who teaches each batch and on what terms. Contract mentors are paid by bank transfer; staff mentors through payroll."
                actions={
                    <>
                        <Button
                            onClick={() => setDialog('assign')}
                            disabled={mentors.length === 0 || batches.length === 0}
                        >
                            Assign to batch
                        </Button>
                        <Button variant="primary" onClick={() => setDialog('mentor')}>
                            Add mentor
                        </Button>
                    </>
                }
            />

            <div className="space-y-6">
                <Panel title="Mentors" flush>
                    {mentors.length === 0 ? (
                        <Empty
                            title="No mentors yet"
                            hint="Add a mentor, then assign them to a batch with their pay terms."
                        />
                    ) : (
                        <Table head={['Mentor', 'Kind', 'Phone', 'Bank account', 'Batches']}>
                            {mentors.map((mentor) => (
                                <Row key={mentor.id}>
                                    <Cell>
                                        <span className="font-medium text-ink">{mentor.name}</span>
                                    </Cell>
                                    <Cell>
                                        <Badge tone={mentor.kind === 'staff' ? 'info' : 'neutral'}>
                                            {humanize(mentor.kind)}
                                        </Badge>
                                    </Cell>
                                    <Cell>{mentor.phone ?? '—'}</Cell>
                                    <Cell>{mentor.bank_account_no ?? '—'}</Cell>
                                    <Cell>
                                        {assignments
                                            .filter((a) => a.mentor_id === mentor.id)
                                            .map((a) => batchCode(a.batch_id))
                                            .join(', ') || '—'}
                                    </Cell>
                                </Row>
                            ))}
                        </Table>
                    )}
                </Panel>

                <Panel title="Batch assignments" flush>
                    {assignments.length === 0 ? (
                        <Empty title="No assignments yet" />
                    ) : (
                        <Table
                            head={['Batch', 'Mentor', 'Paid on', 'Terms', { label: 'Fixed fee', num: true }, 'Paid']}
                        >
                            {assignments.map((assignment) => (
                                <Row key={assignment.id}>
                                    <Cell>{batchCode(assignment.batch_id)}</Cell>
                                    <Cell>{mentorName(assignment.mentor_id)}</Cell>
                                    <Cell>{humanize(assignment.model)}</Cell>
                                    <Cell>
                                        {terms(assignment)}
                                        {assignment.sessions_from && (
                                            <div className="text-xs text-muted">
                                                Sessions {assignment.sessions_from} to {assignment.sessions_to ?? 'end'}
                                            </div>
                                        )}
                                    </Cell>
                                    <Cell num>
                                        {assignment.model === 'fixed' ? <Money cents={assignment.amount_cents} /> : '—'}
                                    </Cell>
                                    <Cell>{humanize(assignment.timing)}</Cell>
                                </Row>
                            ))}
                        </Table>
                    )}
                </Panel>
            </div>

            <Modal open={dialog === 'mentor'} onClose={close} title="Add mentor">
                <Form
                    action="/academy/mentors"
                    method="post"
                    transform={convert({ ints: ['employee_id'] })}
                    onSuccess={close}
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="grid gap-4 sm:grid-cols-2">
                                <Field label="Name" error={errors.name} className="sm:col-span-2">
                                    <Input name="name" />
                                </Field>
                                <Field label="Kind" error={errors.kind}>
                                    <Select
                                        name="kind"
                                        value={kind}
                                        onChange={(e) => setKind(e.target.value as 'contract' | 'staff')}
                                    >
                                        <option value="contract">Contract (paid by bank transfer)</option>
                                        <option value="staff">Staff (paid through payroll)</option>
                                    </Select>
                                </Field>
                                {kind === 'staff' && (
                                    <Field label="Employee" error={errors.employee_id}>
                                        <Select name="employee_id" defaultValue="">
                                            <option value="" disabled>
                                                Choose the employee
                                            </option>
                                            {employees.map((employee) => (
                                                <option key={employee.id} value={employee.id}>
                                                    {employee.name}
                                                </option>
                                            ))}
                                        </Select>
                                    </Field>
                                )}
                                <Field label="Mobile" error={errors.phone}>
                                    <Input name="phone" inputMode="tel" />
                                </Field>
                                {kind === 'contract' && (
                                    <Field label="Bank account" error={errors.bank_account_no}>
                                        <Input name="bank_account_no" />
                                    </Field>
                                )}
                            </div>
                            <ModalFooter>
                                <Button onClick={close}>Cancel</Button>
                                <Button type="submit" variant="primary" disabled={processing}>
                                    Add mentor
                                </Button>
                            </ModalFooter>
                        </>
                    )}
                </Form>
            </Modal>

            <Modal open={dialog === 'assign'} onClose={close} title="Assign mentor to batch">
                <Form
                    action="/academy/mentor-assignments"
                    method="post"
                    transform={convert({
                        ints: ['batch_id', 'mentor_id', 'sessions_from', 'sessions_to'],
                        cents: ['amount_cents'],
                        percent: ['rate_bps'],
                    })}
                    onSuccess={close}
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="grid gap-4 sm:grid-cols-2">
                                <Field label="Batch" error={errors.batch_id}>
                                    <Select name="batch_id" defaultValue="">
                                        <option value="" disabled>
                                            Choose a batch
                                        </option>
                                        {batches.map((batch) => (
                                            <option key={batch.id} value={batch.id}>
                                                {batch.code}
                                            </option>
                                        ))}
                                    </Select>
                                </Field>
                                <Field label="Mentor" error={errors.mentor_id}>
                                    <Select name="mentor_id" defaultValue="">
                                        <option value="" disabled>
                                            Choose a mentor
                                        </option>
                                        {mentors.map((mentor) => (
                                            <option key={mentor.id} value={mentor.id}>
                                                {mentor.name}
                                            </option>
                                        ))}
                                    </Select>
                                </Field>
                                <Field
                                    label="Paid on"
                                    hint={models.find(([value]) => value === model)?.[2]}
                                    error={errors.model}
                                >
                                    <Select
                                        name="model"
                                        value={model}
                                        onChange={(e) => setModel(e.target.value as PaymentModel)}
                                    >
                                        {models.map(([value, label]) => (
                                            <option key={value} value={value}>
                                                {label}
                                            </option>
                                        ))}
                                    </Select>
                                </Field>
                                {model === 'revenue_share' ? (
                                    <Field label="Share (%)" error={errors.rate_bps}>
                                        <Input name="rate_bps" inputMode="decimal" />
                                    </Field>
                                ) : (
                                    <Field
                                        label={
                                            model === 'hourly'
                                                ? 'Hourly rate (LKR)'
                                                : model === 'per_head'
                                                  ? 'Per student (LKR)'
                                                  : 'Fixed fee (LKR)'
                                        }
                                        error={errors.amount_cents}
                                    >
                                        <Input name="amount_cents" inputMode="decimal" />
                                    </Field>
                                )}
                                <Field label="Paid" error={errors.timing}>
                                    <Select name="timing" defaultValue="monthly">
                                        <option value="monthly">Monthly</option>
                                        <option value="on_collection">As students pay</option>
                                        <option value="batch_end">At the end of the batch</option>
                                    </Select>
                                </Field>
                                <div className="grid grid-cols-2 gap-2">
                                    <Field label="From session" hint="Optional" error={errors.sessions_from}>
                                        <Input name="sessions_from" inputMode="numeric" />
                                    </Field>
                                    <Field label="To session" error={errors.sessions_to}>
                                        <Input name="sessions_to" inputMode="numeric" />
                                    </Field>
                                </div>
                            </div>
                            <ModalFooter>
                                <Button onClick={close}>Cancel</Button>
                                <Button type="submit" variant="primary" disabled={processing}>
                                    Assign
                                </Button>
                            </ModalFooter>
                        </>
                    )}
                </Form>
            </Modal>
        </AcademyLayout>
    );
}
