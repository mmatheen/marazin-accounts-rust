import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import Tabs from '@/components/management/Tabs';
import { Card, Cell, Field, Table, buttonClass, formatMoney, humanize, inputClass } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Agreement, Investor, Payout } from '@/types/management';
import type { Unit } from '@/types/payroll';

interface Props {
    investors: Investor[];
    agreements: Agreement[];
    payouts: (Payout & { investor_agreement_id: number })[];
    units: Unit[];
}

export default function InvestorsIndex({ investors, agreements, payouts, units }: Props) {
    const [tab, setTab] = useState('agreements');
    const investorName = (id: number) => investors.find((i) => i.id === id)?.name ?? `#${id}`;
    const agreement = (id: number) => agreements.find((a) => a.id === id);
    const unitCode = (id: number) => units.find((u) => u.id === id)?.code ?? `#${id}`;

    return (
        <AppLayout title="Investors">
            <p className="text-sm text-muted">
                Profit-share agreements with investors, their monthly statements and what has been paid to them.
            </p>

            <Tabs
                tabs={[
                    { key: 'agreements', label: 'Agreements' },
                    { key: 'payouts', label: 'Payouts' },
                ]}
                current={tab}
                onSelect={setTab}
            />

            {tab === 'agreements' ? (
                <>
                    <Card title={`${agreements.length} agreements`}>
                        <Table
                            head={['Agreement', 'Investor', 'Unit', 'Profit from', 'Invested', 'Share', 'From', 'To']}
                            empty="No agreements yet. Add an investor, then open them to add an agreement."
                        >
                            {agreements.map((a) => (
                                <tr key={a.id}>
                                    <Cell>
                                        <Link href={`/investor-agreements/${a.id}`} className="font-medium underline">
                                            {a.reference}
                                        </Link>
                                    </Cell>
                                    <Cell>
                                        <Link href={`/investors/${a.investor_id}`} className="underline">
                                            {investorName(a.investor_id)}
                                        </Link>
                                    </Cell>
                                    <Cell>{unitCode(a.business_unit_id)}</Cell>
                                    <Cell>
                                        {humanize(a.scope_type)}: {a.scope_name}
                                    </Cell>
                                    <Cell right>{formatMoney(a.amount)}</Cell>
                                    <Cell right>{Number(a.profit_share_percent)}%</Cell>
                                    <Cell>{a.starts_on}</Cell>
                                    <Cell>{a.ends_on ?? 'Open'}</Cell>
                                </tr>
                            ))}
                        </Table>
                    </Card>

                    <Card title="Investors">
                        <Table head={['Name', 'Email', 'Phone', 'Can sign in']} empty="No investors yet.">
                            {investors.map((investor) => (
                                <tr key={investor.id}>
                                    <Cell>
                                        <Link href={`/investors/${investor.id}`} className="font-medium underline">
                                            {investor.name}
                                        </Link>
                                    </Cell>
                                    <Cell>{investor.email ?? '—'}</Cell>
                                    <Cell>{investor.phone ?? '—'}</Cell>
                                    <Cell>{investor.user_id ? 'Yes' : 'No'}</Cell>
                                </tr>
                            ))}
                        </Table>
                    </Card>

                    <Card title="Add an investor">
                        <Form action="/investors" method="post" resetOnSuccess className="grid gap-3 md:grid-cols-4">
                            {({ errors, processing }) => (
                                <>
                                    <Field label="Name" error={errors.name}>
                                        <input name="name" className={inputClass} />
                                    </Field>
                                    <Field label="Email" error={errors.email}>
                                        <input name="email" type="email" className={inputClass} />
                                    </Field>
                                    <Field label="Phone" error={errors.phone}>
                                        <input name="phone" className={inputClass} />
                                    </Field>
                                    <div className="flex items-end">
                                        <button type="submit" disabled={processing} className={buttonClass}>
                                            Add investor
                                        </button>
                                    </div>
                                </>
                            )}
                        </Form>
                    </Card>
                </>
            ) : (
                <Card title={`${payouts.length} payouts`}>
                    <Table
                        head={['Paid on', 'Investor', 'Agreement', 'Amount', 'Reference']}
                        empty="No payouts yet. Record them on an agreement."
                    >
                        {payouts.map((payout) => {
                            const a = agreement(payout.investor_agreement_id);
                            return (
                                <tr key={payout.id}>
                                    <Cell>{payout.paid_on}</Cell>
                                    <Cell>{a ? investorName(a.investor_id) : '—'}</Cell>
                                    <Cell>
                                        <Link
                                            href={`/investor-agreements/${payout.investor_agreement_id}`}
                                            className="underline"
                                        >
                                            {a?.reference ?? `#${payout.investor_agreement_id}`}
                                        </Link>
                                    </Cell>
                                    <Cell right>{formatMoney(payout.amount)}</Cell>
                                    <Cell>{payout.reference ?? '—'}</Cell>
                                </tr>
                            );
                        })}
                    </Table>
                </Card>
            )}
        </AppLayout>
    );
}
