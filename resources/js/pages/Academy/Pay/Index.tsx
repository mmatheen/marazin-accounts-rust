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
    StatusBadge,
    Table,
    Tabs,
    Textarea,
    formatCents,
    formatDate,
    humanize,
    useTab,
} from '@/components/academy/kit';
import { convert, today } from '@/components/academy/forms';
import AcademyLayout from '@/layouts/AcademyLayout';
import type {
    BatchChoice,
    Choice,
    CommissionPayout,
    MentorPayout,
    MentorTimesheet,
    PaymentModel,
    SalesAgent,
    SalesTarget,
} from '@/types/academy';

interface Assignment {
    id: number;
    batch_id: number;
    mentor: string;
    model: PaymentModel;
}

interface Props {
    payouts: MentorPayout[];
    timesheets: MentorTimesheet[];
    assignments: Assignment[];
    commissions: CommissionPayout[];
    targets: SalesTarget[];
    agents: SalesAgent[];
    batches: BatchChoice[];
    bank_accounts: Choice[];
}

const tabs = ['payouts', 'timesheets', 'commission'] as const;

type Dialog =
    | { kind: 'calculate_payout' }
    | { kind: 'pay_payout'; payout: MentorPayout }
    | { kind: 'timesheet' }
    | { kind: 'calculate_commission' }
    | { kind: 'approve_commission'; commission: CommissionPayout }
    | { kind: 'pay_commission'; commission: CommissionPayout }
    | null;

export default function PayIndex(props: Props) {
    const { payouts, timesheets, assignments, commissions, targets, agents, batches, bank_accounts } = props;
    const [tab, setTab] = useTab(tabs, 'payouts');
    const [dialog, setDialog] = useState<Dialog>(null);
    const close = () => setDialog(null);
    const batchCode = (id: number) => batches.find((b) => b.id === id)?.code ?? `#${id}`;
    const assignmentLabel = (id: number) => {
        const a = assignments.find((x) => x.id === id);
        return a ? `${a.mentor} · ${batchCode(a.batch_id)}` : `#${id}`;
    };
    const target = (id: number) => targets.find((t) => t.id === id);
    const agentName = (id: number | undefined) => agents.find((a) => a.id === id)?.name ?? '—';
    const hourly = assignments.filter((a) => a.model === 'hourly');

    const primary = {
        payouts: (
            <Button
                variant="primary"
                onClick={() => setDialog({ kind: 'calculate_payout' })}
                disabled={assignments.length === 0}
            >
                Calculate payout
            </Button>
        ),
        timesheets: (
            <Button variant="primary" onClick={() => setDialog({ kind: 'timesheet' })} disabled={hourly.length === 0}>
                Submit timesheet
            </Button>
        ),
        commission: (
            <Button
                variant="primary"
                onClick={() => setDialog({ kind: 'calculate_commission' })}
                disabled={targets.length === 0}
            >
                Calculate commission
            </Button>
        ),
    }[tab];

    return (
        <AcademyLayout title="Mentor and agent pay">
            <PageHeader
                title="Mentor and agent pay"
                description="Mentor payouts and sales commission are worked out from what students actually paid, less refunds, and go through approval before they're paid."
                actions={primary}
            />

            <Tabs
                current={tab}
                onChange={setTab}
                tabs={[
                    { id: 'payouts', label: 'Mentor payouts', count: payouts.length },
                    { id: 'timesheets', label: 'Timesheets', count: timesheets.length },
                    { id: 'commission', label: 'Sales commission', count: commissions.length },
                ]}
            />

            {tab === 'payouts' && (
                <Panel flush>
                    {payouts.length === 0 ? (
                        <Empty
                            title="No mentor payouts yet"
                            hint="Calculate a payout to see what a mentor has earned to date."
                        />
                    ) : (
                        <Table
                            head={[
                                'Mentor',
                                'Up to',
                                'Paid through',
                                { label: 'Earned to date', num: true },
                                { label: 'Paid before', num: true },
                                { label: 'Refunds', num: true },
                                { label: 'This payout', num: true },
                                'Status',
                                '',
                            ]}
                        >
                            {payouts.map((payout) => (
                                <Row key={payout.id}>
                                    <Cell>{assignmentLabel(payout.mentor_assignment_id)}</Cell>
                                    <Cell>{formatDate(payout.through_on)}</Cell>
                                    <Cell>{payout.channel === 'payroll' ? 'Payroll' : 'Bank payout'}</Cell>
                                    <Cell num>
                                        <Money cents={payout.earned_to_date_cents} />
                                    </Cell>
                                    <Cell num>
                                        <Money cents={payout.previously_paid_cents} mutedZero />
                                    </Cell>
                                    <Cell num>
                                        <Money cents={payout.refunds_deducted_cents} mutedZero />
                                    </Cell>
                                    <Cell num>
                                        <Money cents={payout.amount_cents} />
                                    </Cell>
                                    <Cell>
                                        {payout.paid_on ? (
                                            <Badge tone="ok">Paid {formatDate(payout.paid_on)}</Badge>
                                        ) : (
                                            <StatusBadge status={payout.approval_status} />
                                        )}
                                    </Cell>
                                    <Cell>
                                        {payout.approval_status === 'approved' &&
                                            payout.channel === 'payout' &&
                                            !payout.paid_on &&
                                            payout.amount_cents > 0 && (
                                                <Button
                                                    size="sm"
                                                    variant="primary"
                                                    onClick={() => setDialog({ kind: 'pay_payout', payout })}
                                                >
                                                    Pay
                                                </Button>
                                            )}
                                    </Cell>
                                </Row>
                            ))}
                        </Table>
                    )}
                </Panel>
            )}

            {tab === 'timesheets' && (
                <Panel flush>
                    {timesheets.length === 0 ? (
                        <Empty title="No timesheets yet" hint="Hourly mentors are paid for approved hours." />
                    ) : (
                        <Table head={['Mentor', 'Worked on', { label: 'Hours', num: true }, 'Notes', 'Status']}>
                            {timesheets.map((sheet) => (
                                <Row key={sheet.id}>
                                    <Cell>{assignmentLabel(sheet.mentor_assignment_id)}</Cell>
                                    <Cell>{formatDate(sheet.worked_on)}</Cell>
                                    <Cell num>{(sheet.minutes / 60).toFixed(2)}</Cell>
                                    <Cell>{sheet.notes ?? '—'}</Cell>
                                    <Cell>
                                        <StatusBadge status={sheet.approval_status} />
                                    </Cell>
                                </Row>
                            ))}
                        </Table>
                    )}
                </Panel>
            )}

            {tab === 'commission' && (
                <Panel flush>
                    {commissions.length === 0 ? (
                        <Empty
                            title="No commission worked out yet"
                            hint="Set a target for an agent, then calculate commission when the period ends."
                        />
                    ) : (
                        <Table
                            head={[
                                'Agent',
                                'Period',
                                { label: 'Collected', num: true },
                                { label: 'Refunds', num: true },
                                { label: 'Of target', num: true },
                                { label: 'Suggested', num: true },
                                { label: 'Final', num: true },
                                'Status',
                                '',
                            ]}
                        >
                            {commissions.map((commission) => {
                                const t = target(commission.sales_target_id);
                                return (
                                    <Row key={commission.id}>
                                        <Cell>{agentName(t?.sales_agent_id)}</Cell>
                                        <Cell>
                                            {t ? `${formatDate(t.starts_on)} to ${formatDate(t.ends_on)}` : '—'}
                                        </Cell>
                                        <Cell num>
                                            <Money cents={commission.collected_cents} />
                                        </Cell>
                                        <Cell num>
                                            <Money cents={commission.refunds_cents} mutedZero />
                                        </Cell>
                                        <Cell num>{(commission.achievement_bps / 100).toFixed(1)}%</Cell>
                                        <Cell num>
                                            <Money cents={commission.suggested_cents} />
                                        </Cell>
                                        <Cell num>
                                            {commission.approved_cents === null ? (
                                                '—'
                                            ) : (
                                                <Money cents={commission.approved_cents} />
                                            )}
                                        </Cell>
                                        <Cell>
                                            {commission.paid_on ? (
                                                <Badge tone="ok">Paid {formatDate(commission.paid_on)}</Badge>
                                            ) : (
                                                <StatusBadge status={commission.approval_status} />
                                            )}
                                        </Cell>
                                        <Cell>
                                            {commission.approval_status === 'pending' && (
                                                <Button
                                                    size="sm"
                                                    onClick={() =>
                                                        setDialog({ kind: 'approve_commission', commission })
                                                    }
                                                >
                                                    Approve
                                                </Button>
                                            )}
                                            {commission.approval_status === 'approved' && !commission.paid_on && (
                                                <Button
                                                    size="sm"
                                                    variant="primary"
                                                    onClick={() => setDialog({ kind: 'pay_commission', commission })}
                                                >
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
            )}

            <Modal open={dialog?.kind === 'calculate_payout'} onClose={close} title="Calculate mentor payout">
                <Form
                    action="/academy/mentor-payouts"
                    method="post"
                    transform={convert({ ints: ['mentor_assignment_id'] })}
                    onSuccess={close}
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="grid gap-4 sm:grid-cols-2">
                                <Field label="Mentor and batch" error={errors.mentor_assignment_id}>
                                    <Select name="mentor_assignment_id" defaultValue="">
                                        <option value="" disabled>
                                            Choose an assignment
                                        </option>
                                        {assignments.map((a) => (
                                            <option key={a.id} value={a.id}>
                                                {a.mentor} · {batchCode(a.batch_id)} ({humanize(a.model)})
                                            </option>
                                        ))}
                                    </Select>
                                </Field>
                                <Field label="Earned up to" error={errors.through_on}>
                                    <Input name="through_on" type="date" defaultValue={today()} />
                                </Field>
                            </div>
                            <p className="mt-4 text-sm text-muted">
                                Pays what's been earned to date, less earlier payouts and any refunds the mentor bears.
                                Staff mentors are paid through payroll.
                            </p>
                            <ModalFooter>
                                <Button onClick={close}>Cancel</Button>
                                <Button type="submit" variant="primary" disabled={processing}>
                                    Calculate
                                </Button>
                            </ModalFooter>
                        </>
                    )}
                </Form>
            </Modal>

            <Modal open={dialog?.kind === 'timesheet'} onClose={close} title="Submit timesheet">
                <TimesheetForm hourly={hourly} batchCode={batchCode} onDone={close} />
            </Modal>

            <Modal open={dialog?.kind === 'pay_payout'} onClose={close} title="Pay mentor payout">
                {dialog?.kind === 'pay_payout' && (
                    <PayForm
                        action={`/academy/mentor-payouts/${dialog.payout.id}/payment`}
                        summary={`${formatCents(dialog.payout.amount_cents)} to ${assignmentLabel(dialog.payout.mentor_assignment_id)}.`}
                        bank_accounts={bank_accounts}
                        onDone={close}
                    />
                )}
            </Modal>

            <Modal open={dialog?.kind === 'calculate_commission'} onClose={close} title="Calculate commission">
                <Form
                    action="/academy/commission-payouts"
                    method="post"
                    transform={convert({ ints: ['sales_target_id'] })}
                    onSuccess={close}
                >
                    {({ errors, processing }) => (
                        <>
                            <Field label="Target" error={errors.sales_target_id}>
                                <Select name="sales_target_id" defaultValue="">
                                    <option value="" disabled>
                                        Choose a target
                                    </option>
                                    {targets.map((t) => (
                                        <option key={t.id} value={t.id}>
                                            {agentName(t.sales_agent_id)}: {formatDate(t.starts_on)} to{' '}
                                            {formatDate(t.ends_on)}
                                        </option>
                                    ))}
                                </Select>
                            </Field>
                            <p className="mt-4 text-sm text-muted">
                                Uses what the agent's students paid in the period, less refunds. Below target earns the
                                base rate; at or above it, the bonus rate on everything.
                            </p>
                            <ModalFooter>
                                <Button onClick={close}>Cancel</Button>
                                <Button type="submit" variant="primary" disabled={processing}>
                                    Calculate
                                </Button>
                            </ModalFooter>
                        </>
                    )}
                </Form>
            </Modal>

            <Modal open={dialog?.kind === 'approve_commission'} onClose={close} title="Approve commission">
                {dialog?.kind === 'approve_commission' && (
                    <Form
                        action={`/academy/commission-payouts/${dialog.commission.id}/approval`}
                        method="post"
                        transform={convert({ cents: ['approved_cents'] })}
                        onSuccess={close}
                    >
                        {({ errors, processing }) => (
                            <>
                                <p className="mb-4 text-sm text-muted">
                                    Suggested {formatCents(dialog.commission.suggested_cents)}.
                                </p>
                                <div className="grid gap-4 sm:grid-cols-2">
                                    <Field
                                        label="Final amount (LKR)"
                                        hint="Leave blank to approve the suggestion."
                                        error={errors.approved_cents}
                                    >
                                        <Input name="approved_cents" inputMode="decimal" />
                                    </Field>
                                    <Field label="Note" error={errors.note} className="sm:col-span-2">
                                        <Textarea name="note" />
                                    </Field>
                                </div>
                                {errors.payout && <p className="mt-2 text-sm text-bad">{errors.payout}</p>}
                                <ModalFooter>
                                    <Button onClick={close}>Cancel</Button>
                                    <Button type="submit" variant="primary" disabled={processing}>
                                        Approve
                                    </Button>
                                </ModalFooter>
                            </>
                        )}
                    </Form>
                )}
            </Modal>

            <Modal open={dialog?.kind === 'pay_commission'} onClose={close} title="Pay commission">
                {dialog?.kind === 'pay_commission' && (
                    <PayForm
                        action={`/academy/commission-payouts/${dialog.commission.id}/payment`}
                        summary={`${formatCents(dialog.commission.approved_cents ?? dialog.commission.suggested_cents)} to ${agentName(
                            target(dialog.commission.sales_target_id)?.sales_agent_id,
                        )}.`}
                        bank_accounts={bank_accounts}
                        onDone={close}
                    />
                )}
            </Modal>
        </AcademyLayout>
    );
}

function PayForm({
    action,
    summary,
    bank_accounts,
    onDone,
}: {
    action: string;
    summary: string;
    bank_accounts: Choice[];
    onDone: () => void;
}) {
    return (
        <Form action={action} method="post" transform={convert({ ints: ['bank_account_id'] })} onSuccess={onDone}>
            {({ errors, processing }) => (
                <>
                    <p className="mb-4 text-sm text-muted">{summary}</p>
                    <div className="grid gap-4 sm:grid-cols-2">
                        <Field label="Paid from" error={errors.bank_account_id}>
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
                        <Field label="Paid on" error={errors.paid_on}>
                            <Input name="paid_on" type="date" defaultValue={today()} />
                        </Field>
                    </div>
                    {errors.payout && <p className="mt-2 text-sm text-bad">{errors.payout}</p>}
                    <ModalFooter>
                        <Button onClick={onDone}>Cancel</Button>
                        <Button type="submit" variant="primary" disabled={processing}>
                            Record payment
                        </Button>
                    </ModalFooter>
                </>
            )}
        </Form>
    );
}

function TimesheetForm({
    hourly,
    batchCode,
    onDone,
}: {
    hourly: Assignment[];
    batchCode: (id: number) => string;
    onDone: () => void;
}) {
    const [assignment, setAssignment] = useState(hourly[0]?.id ?? 0);

    return (
        <Form
            action={`/academy/mentor-assignments/${assignment}/timesheets`}
            method="post"
            transform={(data) => {
                const { hours, ...rest } = convert({})(data);
                return { ...rest, minutes: Math.round(Number(hours ?? 0) * 60) };
            }}
            onSuccess={onDone}
        >
            {({ errors, processing }) => (
                <>
                    <div className="grid gap-4 sm:grid-cols-2">
                        <Field label="Mentor and batch">
                            <Select value={assignment} onChange={(e) => setAssignment(Number(e.target.value))}>
                                {hourly.map((a) => (
                                    <option key={a.id} value={a.id}>
                                        {a.mentor} · {batchCode(a.batch_id)}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                        <Field label="Worked on" error={errors.worked_on}>
                            <Input name="worked_on" type="date" defaultValue={today()} />
                        </Field>
                        <Field label="Hours" error={errors.minutes}>
                            <Input name="hours" inputMode="decimal" />
                        </Field>
                        <Field label="Notes" error={errors.notes} className="sm:col-span-2">
                            <Input name="notes" />
                        </Field>
                    </div>
                    <ModalFooter>
                        <Button onClick={onDone}>Cancel</Button>
                        <Button type="submit" variant="primary" disabled={processing}>
                            Submit for approval
                        </Button>
                    </ModalFooter>
                </>
            )}
        </Form>
    );
}
