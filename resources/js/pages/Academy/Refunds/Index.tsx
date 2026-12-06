import { Form } from '@inertiajs/react';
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
    StatusBadge,
    Table,
    Tabs,
    formatCents,
    formatDate,
    useTab,
} from '@/components/academy/kit';
import { convert, today } from '@/components/academy/forms';
import AcademyLayout from '@/layouts/AcademyLayout';
import type { Choice, Refund } from '@/types/academy';

interface Props {
    refunds: Refund[];
    enrolments: { id: number; student_id: number; student: string; batch_id: number }[];
    assignments: { id: number; batch_id: number; mentor: string }[];
    bank_accounts: Choice[];
}

const tabs = ['waiting', 'to_pay', 'all'] as const;

const toPay = (refund: Refund) =>
    refund.approval_status === 'approved' &&
    refund.settlement === 'cash' &&
    !refund.paid_in_cash &&
    !refund.paid_from_bank_account_id;

export default function RefundsIndex({ refunds, enrolments, assignments, bank_accounts }: Props) {
    const [tab, setTab] = useTab(tabs, 'waiting');
    const [approving, setApproving] = useState<Refund | null>(null);
    const [paying, setPaying] = useState<Refund | null>(null);
    const [bearer, setBearer] = useState<'company' | 'mentor'>('company');
    const enrolment = (id: number) => enrolments.find((e) => e.id === id);
    const waiting = refunds.filter((refund) => refund.approval_status === 'pending');
    const payable = refunds.filter(toPay);
    const shown = tab === 'waiting' ? waiting : tab === 'to_pay' ? payable : refunds;

    return (
        <AcademyLayout title="Refunds">
            <PageHeader
                title="Refunds"
                description="Refunds are requested from a student's enrolment, approved here with who bears the cost, then paid or kept as credit."
            />

            <Tabs
                current={tab}
                onChange={setTab}
                tabs={[
                    { id: 'waiting', label: 'Waiting for approval', count: waiting.length },
                    { id: 'to_pay', label: 'To pay', count: payable.length },
                    { id: 'all', label: 'All', count: refunds.length },
                ]}
            />

            <Panel flush>
                {shown.length === 0 ? (
                    <Empty
                        title={
                            tab === 'waiting'
                                ? 'No refunds waiting for approval'
                                : tab === 'to_pay'
                                  ? 'Nothing to pay out'
                                  : 'No refunds yet'
                        }
                        hint="Request a refund from the student's enrolment page."
                    />
                ) : (
                    <Table
                        head={[
                            'Student',
                            'Requested',
                            'Reason',
                            'Settle as',
                            'Status',
                            { label: 'Refund', num: true },
                            '',
                        ]}
                    >
                        {shown.map((refund) => {
                            const e = enrolment(refund.enrolment_id);
                            return (
                                <Row key={refund.id}>
                                    <NameCell
                                        href={`/academy/enrolments/${refund.enrolment_id}`}
                                        name={e?.student ?? `Enrolment #${refund.enrolment_id}`}
                                        sub={refund.credit_note_number ?? undefined}
                                    />
                                    <Cell>{formatDate(refund.created_at)}</Cell>
                                    <Cell>{refund.reason}</Cell>
                                    <Cell>{refund.settlement === 'cash' ? 'Pay back' : 'Student credit'}</Cell>
                                    <Cell>
                                        <StatusBadge status={refund.approval_status} />
                                        {refund.borne_by && (
                                            <div className="mt-0.5 text-xs text-muted">Borne by {refund.borne_by}</div>
                                        )}
                                    </Cell>
                                    <Cell num>
                                        <Money cents={refund.amount_cents - refund.admin_deduction_cents} />
                                        {refund.admin_deduction_cents > 0 && (
                                            <div className="text-xs text-muted">
                                                after {formatCents(refund.admin_deduction_cents)} deduction
                                            </div>
                                        )}
                                    </Cell>
                                    <Cell>
                                        {refund.approval_status === 'pending' && (
                                            <Button size="sm" onClick={() => setApproving(refund)}>
                                                Approve
                                            </Button>
                                        )}
                                        {toPay(refund) && (
                                            <Button size="sm" variant="primary" onClick={() => setPaying(refund)}>
                                                Pay
                                            </Button>
                                        )}
                                    </Cell>
                                </Row>
                            );
                        })}
                    </Table>
                )}
            </Panel>

            <Modal open={approving !== null} onClose={() => setApproving(null)} title="Approve refund">
                {approving && (
                    <Form
                        action={`/academy/refunds/${approving.id}/approval`}
                        method="post"
                        transform={convert({ ints: ['mentor_assignment_id'] })}
                        onSuccess={() => setApproving(null)}
                    >
                        {({ errors, processing }) => (
                            <>
                                <p className="mb-4 text-sm text-muted">
                                    {formatCents(approving.amount_cents - approving.admin_deduction_cents)} to{' '}
                                    {enrolment(approving.enrolment_id)?.student}. {approving.reason}
                                </p>
                                <div className="grid gap-4 sm:grid-cols-2">
                                    <Field label="Who bears it" error={errors.borne_by}>
                                        <Select
                                            name="borne_by"
                                            value={bearer}
                                            onChange={(e) => setBearer(e.target.value as 'company' | 'mentor')}
                                        >
                                            <option value="company">The company</option>
                                            <option value="mentor">The mentor</option>
                                        </Select>
                                    </Field>
                                    {bearer === 'mentor' && (
                                        <Field
                                            label="Mentor"
                                            hint="Comes off their next payout."
                                            error={errors.mentor_assignment_id}
                                        >
                                            <Select name="mentor_assignment_id" defaultValue="">
                                                <option value="" disabled>
                                                    Choose the mentor
                                                </option>
                                                {assignments
                                                    .filter(
                                                        (a) =>
                                                            a.batch_id === enrolment(approving.enrolment_id)?.batch_id,
                                                    )
                                                    .map((a) => (
                                                        <option key={a.id} value={a.id}>
                                                            {a.mentor}
                                                        </option>
                                                    ))}
                                            </Select>
                                        </Field>
                                    )}
                                </div>
                                {errors.refund && <p className="mt-2 text-sm text-bad">{errors.refund}</p>}
                                <ModalFooter>
                                    <Button onClick={() => setApproving(null)}>Cancel</Button>
                                    <Button type="submit" variant="primary" disabled={processing}>
                                        Approve
                                    </Button>
                                </ModalFooter>
                            </>
                        )}
                    </Form>
                )}
            </Modal>

            <Modal open={paying !== null} onClose={() => setPaying(null)} title="Pay refund">
                {paying && (
                    <Form
                        action={`/academy/refunds/${paying.id}/payment`}
                        method="post"
                        transform={convert({ ints: ['bank_account_id'] })}
                        onSuccess={() => setPaying(null)}
                    >
                        {({ errors, processing }) => (
                            <>
                                <p className="mb-4 text-sm text-muted">
                                    {formatCents(paying.amount_cents - paying.admin_deduction_cents)} to{' '}
                                    {enrolment(paying.enrolment_id)?.student}.
                                </p>
                                <div className="grid gap-4 sm:grid-cols-2">
                                    <Field label="Paid from" error={errors.bank_account_id}>
                                        <Select name="bank_account_id" defaultValue="">
                                            <option value="">Cash</option>
                                            {bank_accounts.map((account) => (
                                                <option key={account.id} value={account.id}>
                                                    {account.name}
                                                </option>
                                            ))}
                                        </Select>
                                    </Field>
                                    <Field label="Paid on" error={errors.paid_on}>
                                        <Input name="paid_on" type="date" defaultValue={today()} />
                                    </Field>
                                </div>
                                {errors.refund && <p className="mt-2 text-sm text-bad">{errors.refund}</p>}
                                <ModalFooter>
                                    <Button onClick={() => setPaying(null)}>Cancel</Button>
                                    <Button type="submit" variant="primary" disabled={processing}>
                                        Record payment
                                    </Button>
                                </ModalFooter>
                            </>
                        )}
                    </Form>
                )}
            </Modal>
        </AcademyLayout>
    );
}
