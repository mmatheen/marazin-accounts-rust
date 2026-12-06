import { Link, useForm } from '@inertiajs/react';
import { useState } from 'react';

import { Cents, accountLabel, nameOf } from '@/components/accounting/kit';
import {
    Button,
    Field,
    Input,
    Modal,
    PageHeader,
    Panel,
    StatusBadge,
    Table,
    Textarea,
    humanize,
} from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Abilities, AccountOption, CostCentreOption, JournalEntry, Place, Unit } from '@/types/accounting';

interface Props {
    journal: JournalEntry;
    units: Unit[];
    locations: Place[];
    accounts: AccountOption[];
    cost_centres: CostCentreOption[];
    today: string;
    can: Abilities;
}

export default function JournalShow({ journal, units, locations, accounts, cost_centres, today, can }: Props) {
    const [reversing, setReversing] = useState(false);
    const lines = journal.lines ?? [];
    const debits = lines.reduce((sum, line) => sum + line.debit_cents, 0);
    const credits = lines.reduce((sum, line) => sum + line.credit_cents, 0);

    return (
        <AppLayout>
            <PageHeader
                back={{ href: '/accounting/journals', label: 'Journals' }}
                title={
                    <span className="flex items-center gap-3">
                        {journal.number ?? `Draft entry #${journal.id}`} <StatusBadge value={journal.status} />
                    </span>
                }
                description={[
                    journal.entry_date,
                    nameOf(units, journal.business_unit_id),
                    nameOf(locations, journal.location_id),
                    humanize(journal.source_type),
                    journal.basis === 'both' ? null : `${humanize(journal.basis)} basis`,
                ]
                    .filter(Boolean)
                    .join(' · ')}
                actions={
                    can.create &&
                    journal.status === 'posted' && (
                        <Button variant="danger" onClick={() => setReversing(true)}>
                            Reverse
                        </Button>
                    )
                }
            />
            <div className="space-y-6">
                <Panel title="Memo">
                    <p className="text-sm whitespace-pre-line">{journal.memo}</p>
                    {journal.reversal_of_id && (
                        <p className="mt-2 text-sm text-muted">
                            Reverses{' '}
                            <Link
                                href={`/accounting/journals/${journal.reversal_of_id}`}
                                className="text-[var(--unit)] hover:underline"
                            >
                                entry #{journal.reversal_of_id}
                            </Link>
                        </p>
                    )}
                </Panel>
                <Panel title="Lines" flush>
                    <Table>
                        <thead>
                            <tr>
                                <th>Account</th>
                                <th>Cost centre</th>
                                <th>Description</th>
                                <th className="num">Debit</th>
                                <th className="num">Credit</th>
                            </tr>
                        </thead>
                        <tbody>
                            {lines.map((line) => (
                                <tr key={line.id}>
                                    <td>
                                        <Link
                                            href={`/accounting/accounts/${line.account_id}`}
                                            className="text-[var(--unit)] hover:underline"
                                        >
                                            {accountLabel(accounts, line.account_id)}
                                        </Link>
                                    </td>
                                    <td>{line.cost_centre_id ? nameOf(cost_centres, line.cost_centre_id) : '—'}</td>
                                    <td>{line.description ?? ''}</td>
                                    <td className="num">
                                        {line.debit_cents > 0 && <Cents value={line.debit_cents} />}
                                    </td>
                                    <td className="num">
                                        {line.credit_cents > 0 && <Cents value={line.credit_cents} />}
                                    </td>
                                </tr>
                            ))}
                            <tr className="font-medium">
                                <td colSpan={3} className="text-right">
                                    Totals
                                </td>
                                <td className="num">
                                    <Cents value={debits} />
                                </td>
                                <td className="num">
                                    <Cents value={credits} />
                                </td>
                            </tr>
                        </tbody>
                    </Table>
                </Panel>
            </div>
            {reversing && <Reverse journal={journal} today={today} onClose={() => setReversing(false)} />}
        </AppLayout>
    );
}

function Reverse({ journal, today, onClose }: { journal: JournalEntry; today: string; onClose: () => void }) {
    const form = useForm({ entry_date: today, memo: `Reversal of ${journal.number ?? `entry #${journal.id}`}` });
    return (
        <Modal
            open
            onClose={onClose}
            title="Reverse this entry"
            footer={
                <>
                    <Button onClick={onClose}>Cancel</Button>
                    <Button
                        variant="danger"
                        disabled={form.processing}
                        onClick={() => form.post(`/accounting/journals/${journal.id}/reversal`, { onSuccess: onClose })}
                    >
                        Send for approval
                    </Button>
                </>
            }
        >
            <div className="space-y-4">
                <p className="text-sm text-muted">
                    Posted entries are never changed. Once approved, a mirror entry posts on the date below.
                </p>
                <Field label="Reversal date" error={form.errors.entry_date}>
                    <Input
                        type="date"
                        value={form.data.entry_date}
                        onChange={(e) => form.setData('entry_date', e.target.value)}
                    />
                </Field>
                <Field label="Memo" error={form.errors.memo}>
                    <Textarea value={form.data.memo} onChange={(e) => form.setData('memo', e.target.value)} />
                </Field>
            </div>
        </Modal>
    );
}
