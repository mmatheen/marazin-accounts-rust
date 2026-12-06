import { router } from '@inertiajs/react';
import { useState } from 'react';

import { Cents } from '@/components/accounting/kit';
import PartyForm from '@/components/accounting/PartyForm';
import { Button, Field, Figure, FigureStrip, Input, PageHeader, Panel, Table, humanize } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Abilities, Client, Statement } from '@/types/accounting';

export default function ClientShow({
    client,
    statement,
    can,
}: {
    client: Client;
    statement: Statement;
    can: Abilities;
}) {
    const [editing, setEditing] = useState(false);
    const [from, setFrom] = useState(statement.from);
    const [to, setTo] = useState(statement.to);

    return (
        <AppLayout>
            <PageHeader
                back={{ href: '/sales/clients', label: 'Clients' }}
                title={client.name}
                description={[client.email, client.phone, `${client.credit_days} credit days`]
                    .filter(Boolean)
                    .join(' · ')}
                actions={can.create && <Button onClick={() => setEditing(true)}>Edit client</Button>}
            />
            <FigureStrip>
                <Figure
                    label="Opening balance"
                    value={<Cents value={statement.opening_balance_cents} />}
                    sub={statement.from}
                />
                <Figure
                    label="Invoiced in period"
                    value={<Cents value={statement.rows.reduce((sum, row) => sum + row.debit_cents, 0)} />}
                />
                <Figure
                    label="Paid and credited"
                    value={<Cents value={statement.rows.reduce((sum, row) => sum + row.credit_cents, 0)} />}
                />
                <Figure label="Owed now" value={<Cents value={statement.closing_balance_cents} />} sub={statement.to} />
            </FigureStrip>
            <Panel
                title="Statement"
                flush
                actions={
                    <form
                        className="flex items-end gap-2"
                        onSubmit={(event) => {
                            event.preventDefault();
                            router.get(`/sales/clients/${client.id}`, { from, to }, { preserveState: true });
                        }}
                    >
                        <Field label="From">
                            <Input
                                type="date"
                                className="w-40"
                                value={from}
                                onChange={(e) => setFrom(e.target.value)}
                            />
                        </Field>
                        <Field label="To">
                            <Input type="date" className="w-40" value={to} onChange={(e) => setTo(e.target.value)} />
                        </Field>
                        <Button type="submit" size="md">
                            Show
                        </Button>
                    </form>
                }
            >
                <Table>
                    <thead>
                        <tr>
                            <th>Date</th>
                            <th>Type</th>
                            <th>Number</th>
                            <th className="num">Charged</th>
                            <th className="num">Paid or credited</th>
                            <th className="num">Balance</th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr>
                            <td>{statement.from}</td>
                            <td colSpan={4} className="text-muted">
                                Opening balance
                            </td>
                            <td className="num">
                                <Cents value={statement.opening_balance_cents} />
                            </td>
                        </tr>
                        {statement.rows.map((row, index) => (
                            <tr key={index}>
                                <td>{row.date}</td>
                                <td>{humanize(row.kind)}</td>
                                <td>{row.number}</td>
                                <td className="num">
                                    <Cents muted value={row.debit_cents} />
                                </td>
                                <td className="num">
                                    <Cents muted value={row.credit_cents} />
                                </td>
                                <td className="num">
                                    <Cents value={row.balance_cents} />
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </Table>
            </Panel>
            <PartyForm
                open={editing}
                onClose={() => setEditing(false)}
                kind="client"
                action={`/sales/clients/${client.id}`}
                method="patch"
                party={client}
            />
        </AppLayout>
    );
}
