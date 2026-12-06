import { Form } from '@inertiajs/react';
import { useState } from 'react';

import {
    Button,
    Cell,
    Empty,
    Field,
    Figure,
    Figures,
    Input,
    Modal,
    ModalFooter,
    Money,
    NameCell,
    PageHeader,
    Panel,
    Row,
    Select,
    StatusBadge,
    Table,
    formatDate,
} from '@/components/academy/kit';
import { convert, today } from '@/components/academy/forms';
import AcademyLayout from '@/layouts/AcademyLayout';
import type { BatchChoice, Choice, Enrolment, Student } from '@/types/academy';

interface Props {
    account: {
        student: Student;
        credit_cents: number;
        enrolments: { enrolment: Enrolment; invoice_number: string; balance_cents: number }[];
    };
    batches: BatchChoice[];
    agents: Choice[];
}

export default function StudentShow({ account, batches, agents }: Props) {
    const { student, credit_cents, enrolments } = account;
    const [enrolling, setEnrolling] = useState(false);
    const [editing, setEditing] = useState(false);
    const owed = enrolments.reduce((sum, row) => sum + Math.max(row.balance_cents, 0), 0);
    const batchCode = (id: number) => batches.find((batch) => batch.id === id)?.code ?? `#${id}`;

    return (
        <AcademyLayout title={student.name}>
            <PageHeader
                back={{ href: '/academy/students', label: 'Students' }}
                title={student.name}
                description={[student.student_no, student.phone, student.email].filter(Boolean).join(' · ')}
                actions={
                    <>
                        <Button onClick={() => setEditing(true)}>Edit details</Button>
                        <Button variant="primary" onClick={() => setEnrolling(true)}>
                            Enrol in a batch
                        </Button>
                    </>
                }
            />

            <div className="space-y-6">
                <Figures>
                    <Figure
                        label="Still to pay"
                        value={<Money cents={owed} />}
                        sub="Across all enrolments, due or not"
                    />
                    <Figure
                        label="Credit held"
                        value={<Money cents={credit_cents} />}
                        sub="Used first on the next payment"
                    />
                    <Figure label="Enrolments" value={enrolments.length} />
                    <Figure label="NIC" value={student.nic ?? '—'} />
                </Figures>

                <Panel title="Enrolments" flush>
                    {enrolments.length === 0 ? (
                        <Empty title="Not enrolled yet" hint="Enrol the student in a batch to issue their invoice." />
                    ) : (
                        <Table head={['Batch', 'Enrolled', 'Status', { label: 'Balance', num: true }]}>
                            {enrolments.map(({ enrolment, invoice_number, balance_cents }) => (
                                <Row key={enrolment.id}>
                                    <NameCell
                                        href={`/academy/enrolments/${enrolment.id}`}
                                        name={batchCode(enrolment.batch_id)}
                                        sub={invoice_number}
                                    />
                                    <Cell>{formatDate(enrolment.enrolled_on)}</Cell>
                                    <Cell>
                                        <StatusBadge status={enrolment.status} />
                                    </Cell>
                                    <Cell num>
                                        <Money cents={balance_cents} mutedZero />
                                    </Cell>
                                </Row>
                            ))}
                        </Table>
                    )}
                </Panel>
            </div>

            <Modal open={enrolling} onClose={() => setEnrolling(false)} title="Enrol in a batch">
                <Form
                    action="/academy/enrolments"
                    method="post"
                    transform={convert({ ints: ['student_id', 'batch_id', 'sales_agent_id'] })}
                >
                    {({ errors, processing }) => (
                        <>
                            <input type="hidden" name="student_id" value={student.id} />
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
                                <Field label="Enrolled on" error={errors.enrolled_on}>
                                    <Input name="enrolled_on" type="date" defaultValue={today()} />
                                </Field>
                                <Field
                                    label="Sales agent"
                                    hint="Commission is worked out from what this student pays."
                                    error={errors.sales_agent_id}
                                >
                                    <Select name="sales_agent_id" defaultValue="">
                                        <option value="">No agent</option>
                                        {agents.map((agent) => (
                                            <option key={agent.id} value={agent.id}>
                                                {agent.name}
                                            </option>
                                        ))}
                                    </Select>
                                </Field>
                            </div>
                            <p className="mt-4 text-sm text-muted">
                                The invoice is issued for the full course fee, payable on the course's default plan.
                            </p>
                            {errors.plan && <p className="mt-2 text-sm text-bad">{errors.plan}</p>}
                            <ModalFooter>
                                <Button onClick={() => setEnrolling(false)}>Cancel</Button>
                                <Button type="submit" variant="primary" disabled={processing}>
                                    Enrol and issue invoice
                                </Button>
                            </ModalFooter>
                        </>
                    )}
                </Form>
            </Modal>

            <Modal open={editing} onClose={() => setEditing(false)} title="Edit details">
                <Form
                    action={`/academy/students/${student.id}`}
                    method="patch"
                    transform={convert({ bools: ['email_receipts'] })}
                    onSuccess={() => setEditing(false)}
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="grid gap-4 sm:grid-cols-2">
                                <Field label="Full name" error={errors.name} className="sm:col-span-2">
                                    <Input name="name" defaultValue={student.name} />
                                </Field>
                                <Field label="Mobile" error={errors.phone}>
                                    <Input name="phone" defaultValue={student.phone ?? ''} />
                                </Field>
                                <Field label="Email" error={errors.email}>
                                    <Input name="email" type="email" defaultValue={student.email ?? ''} />
                                </Field>
                                <Field label="NIC" error={errors.nic}>
                                    <Input name="nic" defaultValue={student.nic ?? ''} />
                                </Field>
                                <Field label="Email receipts too?" error={errors.email_receipts}>
                                    <Select name="email_receipts" defaultValue={String(student.email_receipts)}>
                                        <option value="false">No, SMS only</option>
                                        <option value="true">Yes</option>
                                    </Select>
                                </Field>
                            </div>
                            <ModalFooter>
                                <Button onClick={() => setEditing(false)}>Cancel</Button>
                                <Button type="submit" variant="primary" disabled={processing}>
                                    Save
                                </Button>
                            </ModalFooter>
                        </>
                    )}
                </Form>
            </Modal>
        </AcademyLayout>
    );
}
