import { Form, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import { useState } from 'react';

import {
    Badge,
    Button,
    Cell,
    Empty,
    Field,
    FilterBar,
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
    humanize,
    plural,
    useTab,
} from '@/components/academy/ui';
import { convert, today } from '@/components/academy/forms';
import AcademyLayout from '@/layouts/AcademyLayout';
import type { CashHandover, Choice, Paginated, Payment } from '@/types/academy';

type Grouping = 'student' | 'batch' | 'course';

interface Props {
    payments: Paginated<Payment>;
    outstanding: { id: number; name: string; due_cents: number; not_yet_due_cents: number }[];
    group: Grouping;
    uncollectable: {
        enrolment_id: number;
        student_no: string;
        student_name: string;
        batch_code: string;
        dropped_on: string | null;
        drop_reason: string | null;
        uncollectable_cents: number;
    }[];
    handovers: CashHandover[];
    cash_with_me: Payment[];
    colleagues: Choice[];
    bank_accounts: Choice[];
    me: number;
}

const tabs = ['receipts', 'due', 'cash', 'uncollectable'] as const;

const denominations = [5000, 2000, 1000, 500, 100, 50, 20, 10, 5, 2, 1];

export default function CollectionsIndex(props: Props) {
    const { payments, outstanding, group, uncollectable, handovers, cash_with_me } = props;
    const [tab, setTab] = useTab(tabs, 'receipts');
    const waitingForMe = handovers.filter((h) => h.received_by === props.me && !h.acknowledged_at).length;

    return (
        <AcademyLayout title="Fee collections">
            <PageHeader
                title="Fee collections"
                description="Receipts from every channel, what students owe, and onsite cash on its way to the bank."
            />

            <Tabs
                current={tab}
                onChange={setTab}
                tabs={[
                    { id: 'receipts', label: 'Receipts', count: payments.total },
                    { id: 'due', label: 'Due and overdue' },
                    { id: 'cash', label: 'Cash handover', count: cash_with_me.length + waitingForMe || undefined },
                    { id: 'uncollectable', label: 'Uncollectable', count: uncollectable.length },
                ]}
            />

            {tab === 'receipts' && (
                <Panel flush>
                    <FilterBar count={plural(payments.total, 'receipt')}>
                        <Form action="/academy/collections" method="get" className="flex flex-wrap items-end gap-3">
                            <Field label="From">
                                <Input name="from" type="date" />
                            </Field>
                            <Field label="To">
                                <Input name="to" type="date" />
                            </Field>
                            <Field label="Method">
                                <Select name="method" defaultValue="">
                                    <option value="">Any</option>
                                    {[
                                        'cash',
                                        'bank_transfer',
                                        'payhere',
                                        'card',
                                        'cheque',
                                        'instalment_provider',
                                        'student_credit',
                                    ].map((m) => (
                                        <option key={m} value={m}>
                                            {m === 'payhere' ? 'PayHere' : humanize(m)}
                                        </option>
                                    ))}
                                </Select>
                            </Field>
                            <Button type="submit">Filter</Button>
                        </Form>
                    </FilterBar>
                    {payments.data.length === 0 ? (
                        <Empty title="No receipts in this period" />
                    ) : (
                        <Table head={['Receipt', 'Received', 'Method', 'Reference', { label: 'Amount', num: true }]}>
                            {payments.data.map((payment) => (
                                <Row key={payment.id}>
                                    <NameCell
                                        href={`/academy/enrolments/${payment.enrolment_id}`}
                                        name={payment.number}
                                    />
                                    <Cell>{formatDate(payment.received_on)}</Cell>
                                    <Cell>
                                        {payment.method === 'payhere' ? 'PayHere' : humanize(payment.method)}
                                        {payment.custody_status && (
                                            <div className="mt-0.5">
                                                <StatusBadge status={payment.custody_status} />
                                            </div>
                                        )}
                                    </Cell>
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

            {tab === 'due' && (
                <Panel flush>
                    <FilterBar
                        count={`${outstanding.length} ${{ student: 'students', batch: 'batches', course: 'courses' }[group]}`}
                    >
                        <Field label="Group by">
                            <Select
                                value={group}
                                onChange={(event) =>
                                    router.get(
                                        '/academy/collections',
                                        { group: event.target.value },
                                        { preserveScroll: true, onSuccess: () => setTab('due') },
                                    )
                                }
                            >
                                <option value="student">Student</option>
                                <option value="batch">Batch</option>
                                <option value="course">Course</option>
                            </Select>
                        </Field>
                    </FilterBar>
                    {outstanding.length === 0 ? (
                        <Empty title="Nothing owed" hint="Every active student is paid up." />
                    ) : (
                        <Table
                            head={[
                                humanize(group),
                                { label: 'Due now', num: true },
                                { label: 'Still to come', num: true },
                            ]}
                        >
                            {outstanding.map((row) => (
                                <Row key={row.id}>
                                    {group === 'student' ? (
                                        <NameCell href={`/academy/students/${row.id}`} name={row.name} />
                                    ) : group === 'batch' ? (
                                        <NameCell href={`/academy/batches/${row.id}`} name={row.name} />
                                    ) : (
                                        <Cell>{row.name}</Cell>
                                    )}
                                    <Cell num>
                                        <Money cents={row.due_cents} mutedZero />
                                    </Cell>
                                    <Cell num>
                                        <Money cents={row.not_yet_due_cents} mutedZero />
                                    </Cell>
                                </Row>
                            ))}
                        </Table>
                    )}
                </Panel>
            )}

            {tab === 'cash' && <CashHandovers {...props} />}

            {tab === 'uncollectable' && (
                <Panel flush>
                    {uncollectable.length === 0 ? (
                        <Empty title="Nothing written off" hint="Balances left when a student drops out appear here." />
                    ) : (
                        <Table
                            head={['Student', 'Batch', 'Dropped out', 'Reason', { label: 'Uncollectable', num: true }]}
                        >
                            {uncollectable.map((row) => (
                                <Row key={row.enrolment_id}>
                                    <NameCell
                                        href={`/academy/enrolments/${row.enrolment_id}`}
                                        name={row.student_name}
                                        sub={row.student_no}
                                    />
                                    <Cell>{row.batch_code}</Cell>
                                    <Cell>{formatDate(row.dropped_on)}</Cell>
                                    <Cell>{row.drop_reason ?? '—'}</Cell>
                                    <Cell num>
                                        <Money cents={row.uncollectable_cents} />
                                    </Cell>
                                </Row>
                            ))}
                        </Table>
                    )}
                </Panel>
            )}
        </AcademyLayout>
    );
}

function CashHandovers({ handovers, cash_with_me, colleagues, bank_accounts, me }: Props) {
    const [depositing, setDepositing] = useState<CashHandover | null>(null);
    const form = useForm({
        payment_ids: cash_with_me.map((payment) => payment.id),
        received_by: '',
        counts: Object.fromEntries(denominations.map((value) => [String(value), ''])) as Record<string, string>,
    });
    const { data, setData, errors, processing } = form;
    const selected = cash_with_me.filter((payment) => data.payment_ids.includes(payment.id));
    const receiptsTotal = selected.reduce((sum, payment) => sum + payment.amount_cents, 0);
    const counted = denominations.reduce(
        (sum, value) => sum + value * 100 * Number(data.counts[String(value)] || 0),
        0,
    );
    const name = (id: number) => (id === me ? 'You' : (colleagues.find((c) => c.id === id)?.name ?? `#${id}`));
    const error = (key: string) => (errors as Record<string, string | undefined>)[key];

    const toggle = (id: number) =>
        setData(
            'payment_ids',
            data.payment_ids.includes(id) ? data.payment_ids.filter((x) => x !== id) : [...data.payment_ids, id],
        );

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.transform((d) => ({
            payment_ids: d.payment_ids,
            received_by: Number(d.received_by),
            denominations: Object.fromEntries(
                Object.entries(d.counts)
                    .filter(([, count]) => Number(count) > 0)
                    .map(([value, count]) => [value, Number(count)]),
            ),
        }));
        form.post('/academy/cash-handovers', { preserveScroll: true });
    };

    return (
        <div className="space-y-6">
            <Panel title="Cash with you" flush>
                {cash_with_me.length === 0 ? (
                    <Empty
                        title="No cash to hand over"
                        hint="Cash receipts you record wait here until you hand them over."
                    />
                ) : (
                    <form onSubmit={submit}>
                        <Table head={['', 'Receipt', 'Received', { label: 'Amount', num: true }]}>
                            {cash_with_me.map((payment) => (
                                <Row key={payment.id}>
                                    <Cell>
                                        <input
                                            type="checkbox"
                                            aria-label={`Hand over ${payment.number}`}
                                            checked={data.payment_ids.includes(payment.id)}
                                            onChange={() => toggle(payment.id)}
                                        />
                                    </Cell>
                                    <Cell>{payment.number}</Cell>
                                    <Cell>{formatDate(payment.received_on)}</Cell>
                                    <Cell num>
                                        <Money cents={payment.amount_cents} />
                                    </Cell>
                                </Row>
                            ))}
                        </Table>
                        <div className="space-y-4 border-t border-rule p-4">
                            <div>
                                <p className="mb-2 text-sm font-medium text-ink">Count the notes and coins</p>
                                <div className="grid grid-cols-3 gap-2 sm:grid-cols-6">
                                    {denominations.map((value) => (
                                        <Field key={value} label={`${value.toLocaleString('en-LK')} ×`}>
                                            <Input
                                                inputMode="numeric"
                                                value={data.counts[String(value)]}
                                                onChange={(e) =>
                                                    setData('counts', {
                                                        ...data.counts,
                                                        [String(value)]: e.target.value,
                                                    })
                                                }
                                            />
                                        </Field>
                                    ))}
                                </div>
                                <p className={`mt-2 text-sm ${counted === receiptsTotal ? 'text-ok' : 'text-muted'}`}>
                                    Counted {formatCents(counted)} of {formatCents(receiptsTotal)} in{' '}
                                    {plural(selected.length, 'receipt')}.
                                </p>
                                {error('denominations') && <p className="text-xs text-bad">{error('denominations')}</p>}
                                {error('payment_ids') && <p className="text-xs text-bad">{error('payment_ids')}</p>}
                            </div>
                            <div className="flex flex-wrap items-end gap-3">
                                <Field label="Hand over to" error={errors.received_by} className="min-w-56">
                                    <Select
                                        value={data.received_by}
                                        onChange={(e) => setData('received_by', e.target.value)}
                                    >
                                        <option value="" disabled>
                                            Choose who receives it
                                        </option>
                                        {colleagues.map((colleague) => (
                                            <option key={colleague.id} value={colleague.id}>
                                                {colleague.name}
                                            </option>
                                        ))}
                                    </Select>
                                </Field>
                                <Button type="submit" variant="primary" disabled={processing || selected.length === 0}>
                                    Hand over {formatCents(receiptsTotal)}
                                </Button>
                            </div>
                        </div>
                    </form>
                )}
            </Panel>

            <Panel title="Handovers" flush>
                {handovers.length === 0 ? (
                    <Empty title="No handovers yet" />
                ) : (
                    <Table head={['Handed over', 'From', 'To', 'Status', { label: 'Amount', num: true }, '']}>
                        {handovers.map((handover) => (
                            <Row key={handover.id}>
                                <Cell>{formatDate(handover.created_at)}</Cell>
                                <Cell>{name(handover.handed_over_by)}</Cell>
                                <Cell>{name(handover.received_by)}</Cell>
                                <Cell>
                                    {handover.deposited_on ? (
                                        <Badge tone="ok">Deposited {formatDate(handover.deposited_on)}</Badge>
                                    ) : handover.acknowledged_at ? (
                                        <Badge tone="info">Received, not banked</Badge>
                                    ) : (
                                        <Badge tone="warn">Waiting for receiver</Badge>
                                    )}
                                </Cell>
                                <Cell num>
                                    <Money cents={handover.amount_cents} />
                                </Cell>
                                <Cell>
                                    {!handover.acknowledged_at && handover.received_by === me && (
                                        <Form
                                            action={`/academy/cash-handovers/${handover.id}/acknowledgement`}
                                            method="post"
                                            options={{ preserveScroll: true }}
                                        >
                                            <Button type="submit" size="sm">
                                                Confirm received
                                            </Button>
                                        </Form>
                                    )}
                                    {handover.acknowledged_at && !handover.deposited_on && (
                                        <Button size="sm" onClick={() => setDepositing(handover)}>
                                            Record deposit
                                        </Button>
                                    )}
                                </Cell>
                            </Row>
                        ))}
                    </Table>
                )}
            </Panel>

            <Modal open={depositing !== null} onClose={() => setDepositing(null)} title="Record bank deposit">
                {depositing && (
                    <Form
                        action={`/academy/cash-handovers/${depositing.id}/deposit`}
                        method="post"
                        transform={convert({ ints: ['bank_account_id'] })}
                        onSuccess={() => setDepositing(null)}
                        options={{ preserveScroll: true }}
                    >
                        {({ errors: depositErrors, processing: depositing_ }) => (
                            <>
                                <p className="mb-4 text-sm text-muted">
                                    {formatCents(depositing.amount_cents)} banked from this handover.
                                </p>
                                <div className="grid gap-4 sm:grid-cols-2">
                                    <Field label="Bank account" error={depositErrors.bank_account_id}>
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
                                    <Field label="Deposited on" error={depositErrors.deposited_on}>
                                        <Input name="deposited_on" type="date" defaultValue={today()} />
                                    </Field>
                                    <Field
                                        label="Slip reference"
                                        error={depositErrors.reference}
                                        className="sm:col-span-2"
                                    >
                                        <Input name="reference" />
                                    </Field>
                                </div>
                                <ModalFooter>
                                    <Button onClick={() => setDepositing(null)}>Cancel</Button>
                                    <Button type="submit" variant="primary" disabled={depositing_}>
                                        Record deposit
                                    </Button>
                                </ModalFooter>
                            </>
                        )}
                    </Form>
                )}
            </Modal>
        </div>
    );
}
