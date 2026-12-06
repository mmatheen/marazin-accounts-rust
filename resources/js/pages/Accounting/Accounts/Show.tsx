import { Link, router } from '@inertiajs/react';
import { useState } from 'react';

import { Cents } from '@/components/accounting/kit';
import { Button, Field, Figure, FigureStrip, Input, PageHeader, Panel, Select, Table, humanize } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { AccountLedger, Basis, Unit } from '@/types/accounting';

interface Props {
    ledger: AccountLedger;
    filters: { business_unit_id: number | null; from: string | null; to: string | null; basis: Basis | null };
    units: Unit[];
}

export default function AccountShow({ ledger, filters, units }: Props) {
    const { account, opening_balance_cents, lines } = ledger;
    const [form, setForm] = useState({
        business_unit_id: filters.business_unit_id ? String(filters.business_unit_id) : '',
        from: filters.from ?? '',
        to: filters.to ?? '',
        basis: filters.basis ?? 'accrual',
    });
    const debits = lines.reduce((sum, line) => sum + line.debit_cents, 0);
    const credits = lines.reduce((sum, line) => sum + line.credit_cents, 0);
    const closing = lines.length > 0 ? lines[lines.length - 1].running_balance_cents : opening_balance_cents;
    const show = () =>
        router.get(
            `/accounting/accounts/${account.id}`,
            Object.fromEntries(Object.entries(form).filter(([, value]) => value !== '')),
            { preserveState: true },
        );

    return (
        <AppLayout>
            <PageHeader
                back={{ href: '/accounting/accounts', label: 'Chart of accounts' }}
                title={`${account.code} ${account.name}`}
                description={`${humanize(account.account_type)} account${account.description ? ` · ${account.description}` : ''}`}
            />
            <Panel className="mb-6">
                <div className="flex flex-wrap items-end gap-3">
                    <Field label="Unit">
                        <Select
                            className="w-48"
                            value={form.business_unit_id}
                            onChange={(e) => setForm({ ...form, business_unit_id: e.target.value })}
                        >
                            <option value="">All units</option>
                            {units.map((unit) => (
                                <option key={unit.id} value={unit.id}>
                                    {unit.name}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <Field label="From">
                        <Input
                            type="date"
                            className="w-40"
                            value={form.from}
                            onChange={(e) => setForm({ ...form, from: e.target.value })}
                        />
                    </Field>
                    <Field label="To">
                        <Input
                            type="date"
                            className="w-40"
                            value={form.to}
                            onChange={(e) => setForm({ ...form, to: e.target.value })}
                        />
                    </Field>
                    <Field label="Basis">
                        <Select
                            className="w-36"
                            value={form.basis}
                            onChange={(e) => setForm({ ...form, basis: e.target.value as Basis })}
                        >
                            <option value="accrual">Accrual</option>
                            <option value="cash">Cash</option>
                        </Select>
                    </Field>
                    <Button onClick={show}>Show</Button>
                </div>
            </Panel>
            <FigureStrip>
                <Figure label="Opening balance" value={<Cents value={opening_balance_cents} />} />
                <Figure label="Debits" value={<Cents value={debits} />} />
                <Figure label="Credits" value={<Cents value={credits} />} />
                <Figure label="Closing balance" value={<Cents value={closing} />} />
            </FigureStrip>
            <Panel title="Entries" flush>
                <Table>
                    <thead>
                        <tr>
                            <th>Date</th>
                            <th>Entry</th>
                            <th>Memo</th>
                            <th className="num">Debit</th>
                            <th className="num">Credit</th>
                            <th className="num">Balance</th>
                        </tr>
                    </thead>
                    <tbody>
                        {lines.length === 0 && (
                            <tr>
                                <td colSpan={6} className="py-8 text-center text-muted">
                                    No entries in this period.
                                </td>
                            </tr>
                        )}
                        {lines.map((line, index) => (
                            <tr key={`${line.journal_entry_id}-${index}`}>
                                <td>{line.entry_date}</td>
                                <td>
                                    <Link
                                        href={`/accounting/journals/${line.journal_entry_id}`}
                                        className="text-[var(--unit)] hover:underline"
                                    >
                                        {line.number ?? `#${line.journal_entry_id}`}
                                    </Link>
                                </td>
                                <td>
                                    {line.memo}
                                    {line.description && <div className="text-xs text-muted">{line.description}</div>}
                                </td>
                                <td className="num">{line.debit_cents > 0 && <Cents value={line.debit_cents} />}</td>
                                <td className="num">{line.credit_cents > 0 && <Cents value={line.credit_cents} />}</td>
                                <td className="num">
                                    <Cents value={line.running_balance_cents} />
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </Table>
            </Panel>
        </AppLayout>
    );
}
