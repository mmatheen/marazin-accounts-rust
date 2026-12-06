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
    PageHeader,
    Panel,
    Row,
    Select,
    StatusBadge,
    Table,
    Tabs,
    Textarea,
    formatDate,
    humanize,
    plural,
    useTab,
} from '@/components/academy/ui';
import { convert, today } from '@/components/academy/forms';
import AcademyLayout from '@/layouts/AcademyLayout';
import type {
    Batch,
    BatchChoice,
    Choice,
    DiscountKind,
    EnrolmentAccount,
    PaymentMethod,
    Student,
} from '@/types/academy';

interface Props {
    account: EnrolmentAccount;
    student: Student;
    batch: Batch;
    batches: BatchChoice[];
    bank_accounts: Choice[];
}

type Action = 'payment' | 'discount' | 'refund' | 'transfer' | 'dropout' | null;

const tabs = ['instalments', 'receipts', 'adjustments', 'invoice'] as const;

const methods: [PaymentMethod, string][] = [
    ['cash', 'Cash'],
    ['bank_transfer', 'Bank transfer'],
    ['card', 'Card'],
    ['cheque', 'Cheque'],
    ['instalment_provider', 'Instalment provider'],
];

const discountKinds: [DiscountKind, string][] = [
    ['early_bird', 'Early bird'],
    ['scholarship', 'Scholarship'],
    ['sibling', 'Sibling'],
    ['referral', 'Referral'],
    ['consultation_credit', 'Consultation credit'],
    ['management', 'Management discretion'],
];

export default function EnrolmentShow({ account, student, batch, batches, bank_accounts }: Props) {
    const { enrolment, invoice, installments, payments, discounts, refunds, balance_cents } = account;
    const [action, setAction] = useState<Action>(null);
    const [tab, setTab] = useTab(tabs, 'instalments');
    const [method, setMethod] = useState<PaymentMethod>('cash');
    const close = () => setAction(null);
    const paid = payments.reduce((sum, payment) => sum + payment.amount_cents, 0);
    const active = enrolment.status === 'active';

    return (
        <AcademyLayout title={`${student.name} · ${batch.code}`}>
            <PageHeader
                back={{ href: `/academy/students/${student.id}`, label: student.name }}
                title={`${batch.code} · ${invoice.number}`}
                badge={<StatusBadge status={enrolment.status} />}
                description={`${student.name} (${student.student_no}), enrolled ${formatDate(enrolment.enrolled_on)}.${
                    enrolment.drop_reason ? ` ${enrolment.drop_reason}.` : ''
                }`}
                actions={
                    active && (
                        <>
                            <Button onClick={() => setAction('discount')}>Discount</Button>
                            <Button onClick={() => setAction('refund')}>Refund</Button>
                            <Button onClick={() => setAction('transfer')}>Transfer batch</Button>
                            <Button onClick={() => setAction('dropout')}>Drop out</Button>
                            <Button variant="primary" onClick={() => setAction('payment')}>
                                Record payment
                            </Button>
                        </>
                    )
                }
            />

            <div className="space-y-6">
                <Figures>
                    <Figure
                        label="Course fee"
                        value={<Money cents={invoice.gross_cents} />}
                        sub={plural(installments.length, 'instalment')}
                    />
                    <Figure label="Discounts" value={<Money cents={invoice.discount_cents} />} />
                    <Figure label="Paid" value={<Money cents={paid} />} sub={plural(payments.length, 'receipt')} />
                    <Figure
                        label={enrolment.uncollectable_cents > 0 ? 'Uncollectable' : 'Balance'}
                        value={
                            <Money
                                cents={
                                    enrolment.uncollectable_cents > 0 ? enrolment.uncollectable_cents : balance_cents
                                }
                            />
                        }
                        sub={
                            enrolment.uncollectable_cents > 0
                                ? 'Written off on dropout'
                                : 'Including instalments not yet due'
                        }
                    />
                </Figures>

                <div>
                    <Tabs
                        current={tab}
                        onChange={setTab}
                        tabs={[
                            { id: 'instalments', label: 'Instalments', count: installments.length },
                            { id: 'receipts', label: 'Receipts', count: payments.length },
                            {
                                id: 'adjustments',
                                label: 'Discounts and refunds',
                                count: discounts.length + refunds.length,
                            },
                            { id: 'invoice', label: 'Invoice' },
                        ]}
                    />

                    {tab === 'instalments' && (
                        <Panel flush>
                            <Table
                                head={[
                                    '#',
                                    'Due',
                                    'Status',
                                    { label: 'Amount', num: true },
                                    { label: 'Paid', num: true },
                                ]}
                            >
                                {installments.map((installment) => (
                                    <Row key={installment.id}>
                                        <Cell>{installment.sequence}</Cell>
                                        <Cell>{formatDate(installment.due_on)}</Cell>
                                        <Cell>
                                            <StatusBadge status={installment.status} />
                                        </Cell>
                                        <Cell num>
                                            <Money cents={installment.amount_cents} />
                                        </Cell>
                                        <Cell num>
                                            <Money cents={installment.paid_cents} mutedZero />
                                        </Cell>
                                    </Row>
                                ))}
                            </Table>
                        </Panel>
                    )}

                    {tab === 'receipts' && (
                        <Panel flush>
                            {payments.length === 0 ? (
                                <Empty title="No payments yet" hint="Record a payment when the student pays." />
                            ) : (
                                <Table
                                    head={[
                                        'Receipt',
                                        'Received',
                                        'Method',
                                        'Reference',
                                        { label: 'Amount', num: true },
                                    ]}
                                >
                                    {payments.map((payment) => (
                                        <Row key={payment.id}>
                                            <Cell>{payment.number}</Cell>
                                            <Cell>{formatDate(payment.received_on)}</Cell>
                                            <Cell>{humanize(payment.method)}</Cell>
                                            <Cell>{payment.reference ?? '—'}</Cell>
                                            <Cell num>
                                                <Money cents={payment.amount_cents} />
                                            </Cell>
                                        </Row>
                                    ))}
                                </Table>
                            )}
                        </Panel>
                    )}

                    {tab === 'adjustments' && (
                        <div className="space-y-6">
                            <Panel title="Discounts" flush>
                                {discounts.length === 0 ? (
                                    <Empty title="No discounts" />
                                ) : (
                                    <Table head={['Kind', 'Why', 'Status', { label: 'Amount', num: true }]}>
                                        {discounts.map((discount) => (
                                            <Row key={discount.id}>
                                                <Cell>{humanize(discount.kind)}</Cell>
                                                <Cell>{discount.description}</Cell>
                                                <Cell>
                                                    <StatusBadge status={discount.approval_status} />
                                                </Cell>
                                                <Cell num>
                                                    <Money cents={discount.amount_cents} />
                                                </Cell>
                                            </Row>
                                        ))}
                                    </Table>
                                )}
                            </Panel>
                            <Panel title="Refunds" flush>
                                {refunds.length === 0 ? (
                                    <Empty title="No refunds" />
                                ) : (
                                    <Table
                                        head={[
                                            'Requested',
                                            'Reason',
                                            'Settled as',
                                            'Status',
                                            { label: 'Amount', num: true },
                                        ]}
                                    >
                                        {refunds.map((refund) => (
                                            <Row key={refund.id}>
                                                <Cell>{formatDate(refund.created_at)}</Cell>
                                                <Cell>{refund.reason}</Cell>
                                                <Cell>
                                                    {refund.settlement === 'cash' ? 'Cash refund' : 'Student credit'}
                                                </Cell>
                                                <Cell>
                                                    <StatusBadge status={refund.approval_status} />
                                                </Cell>
                                                <Cell num>
                                                    <Money cents={refund.amount_cents - refund.admin_deduction_cents} />
                                                </Cell>
                                            </Row>
                                        ))}
                                    </Table>
                                )}
                            </Panel>
                        </div>
                    )}

                    {tab === 'invoice' && (
                        <Panel flush>
                            <Table head={['Line', 'Kind', { label: 'Amount', num: true }]}>
                                {invoice.lines.map((line, index) => (
                                    <Row key={index}>
                                        <Cell>
                                            {line.label}
                                            {line.pass_through && (
                                                <div className="text-xs text-muted">
                                                    Collected for the awarding body
                                                </div>
                                            )}
                                        </Cell>
                                        <Cell>{humanize(line.kind)}</Cell>
                                        <Cell num>
                                            <Money cents={line.amount_cents} />
                                        </Cell>
                                    </Row>
                                ))}
                                <Row>
                                    <Cell>Discounts</Cell>
                                    <Cell />
                                    <Cell num>
                                        −<Money cents={invoice.discount_cents} />
                                    </Cell>
                                </Row>
                                <Row>
                                    <Cell>
                                        <span className="font-medium">Revenue recognised so far</span>
                                    </Cell>
                                    <Cell />
                                    <Cell num>
                                        <Money cents={invoice.revenue_recognised_cents} />
                                    </Cell>
                                </Row>
                            </Table>
                        </Panel>
                    )}
                </div>
            </div>

            <Modal open={action === 'payment'} onClose={close} title="Record payment">
                <Form
                    action="/academy/payments"
                    method="post"
                    transform={convert({ cents: ['amount_cents'], ints: ['enrolment_id', 'bank_account_id'] })}
                    onSuccess={close}
                >
                    {({ errors, processing }) => (
                        <>
                            <input type="hidden" name="enrolment_id" value={enrolment.id} />
                            <div className="grid gap-4 sm:grid-cols-2">
                                <Field label="Amount (LKR)" error={errors.amount_cents}>
                                    <Input name="amount_cents" inputMode="decimal" autoFocus />
                                </Field>
                                <Field label="Received on" error={errors.received_on}>
                                    <Input name="received_on" type="date" defaultValue={today()} />
                                </Field>
                                <Field label="Method" error={errors.method}>
                                    <Select
                                        name="method"
                                        value={method}
                                        onChange={(event) => setMethod(event.target.value as PaymentMethod)}
                                    >
                                        {methods.map(([value, label]) => (
                                            <option key={value} value={value}>
                                                {label}
                                            </option>
                                        ))}
                                    </Select>
                                </Field>
                                {method !== 'cash' && (
                                    <Field label="Paid into" error={errors.bank_account_id}>
                                        <Select name="bank_account_id" defaultValue="">
                                            <option value="" disabled>
                                                Choose a bank account
                                            </option>
                                            {bank_accounts.map((account) => (
                                                <option key={account.id} value={account.id}>
                                                    {account.name}
                                                </option>
                                            ))}
                                        </Select>
                                    </Field>
                                )}
                                <Field
                                    label="Reference"
                                    hint="Slip, cheque or card reference."
                                    error={errors.reference}
                                    className="sm:col-span-2"
                                >
                                    <Input name="reference" />
                                </Field>
                            </div>
                            <p className="mt-4 text-sm text-muted">
                                The payment settles the oldest instalments first. The student gets an SMS receipt.
                            </p>
                            <ModalFooter>
                                <Button onClick={close}>Cancel</Button>
                                <Button type="submit" variant="primary" disabled={processing}>
                                    Record payment
                                </Button>
                            </ModalFooter>
                        </>
                    )}
                </Form>
            </Modal>

            <Modal open={action === 'discount'} onClose={close} title="Give a discount">
                <Form
                    action="/academy/discounts"
                    method="post"
                    transform={convert({ cents: ['amount_cents'], ints: ['enrolment_id'] })}
                    onSuccess={close}
                >
                    {({ errors, processing }) => (
                        <>
                            <input type="hidden" name="enrolment_id" value={enrolment.id} />
                            <div className="grid gap-4 sm:grid-cols-2">
                                <Field label="Kind" error={errors.kind}>
                                    <Select name="kind" defaultValue="early_bird">
                                        {discountKinds.map(([value, label]) => (
                                            <option key={value} value={value}>
                                                {label}
                                            </option>
                                        ))}
                                    </Select>
                                </Field>
                                <Field label="Amount (LKR)" error={errors.amount_cents}>
                                    <Input name="amount_cents" inputMode="decimal" />
                                </Field>
                                <Field label="Why" error={errors.description} className="sm:col-span-2">
                                    <Input name="description" />
                                </Field>
                            </div>
                            <p className="mt-4 text-sm text-muted">
                                Discounts above the approval limit wait for an approver. Once applied, they come off the
                                last instalments first.
                            </p>
                            <ModalFooter>
                                <Button onClick={close}>Cancel</Button>
                                <Button type="submit" variant="primary" disabled={processing}>
                                    Give discount
                                </Button>
                            </ModalFooter>
                        </>
                    )}
                </Form>
            </Modal>

            <Modal open={action === 'refund'} onClose={close} title="Request a refund">
                <Form
                    action="/academy/refunds"
                    method="post"
                    transform={convert({ cents: ['amount_cents', 'admin_deduction_cents'], ints: ['enrolment_id'] })}
                    onSuccess={close}
                >
                    {({ errors, processing }) => (
                        <>
                            <input type="hidden" name="enrolment_id" value={enrolment.id} />
                            <div className="grid gap-4 sm:grid-cols-2">
                                <Field label="Amount (LKR)" hint="Before any deduction." error={errors.amount_cents}>
                                    <Input name="amount_cents" inputMode="decimal" />
                                </Field>
                                <Field label="Admin deduction (LKR)" error={errors.admin_deduction_cents}>
                                    <Input name="admin_deduction_cents" inputMode="decimal" defaultValue="0" />
                                </Field>
                                <Field label="Settle as" error={errors.settlement}>
                                    <Select name="settlement" defaultValue="cash">
                                        <option value="cash">Pay back to the student</option>
                                        <option value="student_credit">Keep as credit for later</option>
                                    </Select>
                                </Field>
                                <Field label="Reason" error={errors.reason} className="sm:col-span-2">
                                    <Textarea name="reason" />
                                </Field>
                            </div>
                            <ModalFooter>
                                <Button onClick={close}>Cancel</Button>
                                <Button type="submit" variant="primary" disabled={processing}>
                                    Send for approval
                                </Button>
                            </ModalFooter>
                        </>
                    )}
                </Form>
            </Modal>

            <Modal open={action === 'transfer'} onClose={close} title="Transfer to another batch">
                <Form
                    action={`/academy/enrolments/${enrolment.id}/transfer`}
                    method="post"
                    transform={convert({ cents: ['deduction_cents', 'discount_cents'], ints: ['batch_id'] })}
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="grid gap-4 sm:grid-cols-2">
                                <Field label="New batch" error={errors.batch_id}>
                                    <Select name="batch_id" defaultValue="">
                                        <option value="" disabled>
                                            Choose a batch
                                        </option>
                                        {batches
                                            .filter((choice) => choice.id !== batch.id)
                                            .map((choice) => (
                                                <option key={choice.id} value={choice.id}>
                                                    {choice.code}
                                                </option>
                                            ))}
                                    </Select>
                                </Field>
                                <Field label="Starts on" error={errors.enrolled_on}>
                                    <Input name="enrolled_on" type="date" defaultValue={today()} />
                                </Field>
                                <Field
                                    label="Transfer deduction (LKR)"
                                    hint="Kept from what was paid."
                                    error={errors.deduction_cents}
                                >
                                    <Input name="deduction_cents" inputMode="decimal" defaultValue="0" />
                                </Field>
                                <Field label="Discount on the new batch (LKR)" error={errors.discount_cents}>
                                    <Input name="discount_cents" inputMode="decimal" defaultValue="0" />
                                </Field>
                                <Field
                                    label="Why the discount"
                                    error={errors.discount_description}
                                    className="sm:col-span-2"
                                >
                                    <Input name="discount_description" />
                                </Field>
                            </div>
                            <p className="mt-4 text-sm text-muted">
                                This enrolment closes as transferred. Everything paid moves across as credit and settles
                                the new invoice.
                            </p>
                            {errors.enrolment && <p className="mt-2 text-sm text-bad">{errors.enrolment}</p>}
                            <ModalFooter>
                                <Button onClick={close}>Cancel</Button>
                                <Button type="submit" variant="primary" disabled={processing}>
                                    Transfer
                                </Button>
                            </ModalFooter>
                        </>
                    )}
                </Form>
            </Modal>

            <Modal open={action === 'dropout'} onClose={close} title="Mark as dropped out">
                <Form action={`/academy/enrolments/${enrolment.id}/dropout`} method="post" onSuccess={close}>
                    {({ errors, processing }) => (
                        <>
                            <div className="grid gap-4 sm:grid-cols-2">
                                <Field label="Dropped out on" error={errors.dropped_on}>
                                    <Input name="dropped_on" type="date" defaultValue={today()} />
                                </Field>
                                <Field label="Reason" error={errors.reason} className="sm:col-span-2">
                                    <Textarea name="reason" />
                                </Field>
                            </div>
                            <p className="mt-4 text-sm text-muted">
                                Instalments still to come are cancelled and the unpaid balance is flagged uncollectable
                                for management. This can't be undone here.
                            </p>
                            {errors.enrolment && <p className="mt-2 text-sm text-bad">{errors.enrolment}</p>}
                            <ModalFooter>
                                <Button onClick={close}>Cancel</Button>
                                <Button type="submit" variant="danger" disabled={processing}>
                                    Mark as dropped out
                                </Button>
                            </ModalFooter>
                        </>
                    )}
                </Form>
            </Modal>
        </AcademyLayout>
    );
}
