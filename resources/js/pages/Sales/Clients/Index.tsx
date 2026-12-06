import { Link } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { useState } from 'react';

import { useUnitScope } from '@/components/accounting/kit';
import PartyForm from '@/components/accounting/PartyForm';
import { Badge, Button, Empty, FilterBar, Input, PageHeader, Panel, Table, UnitTag } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Abilities, Client, Unit } from '@/types/accounting';

export default function ClientsIndex({ clients, units, can }: { clients: Client[]; units: Unit[]; can: Abilities }) {
    const [adding, setAdding] = useState(false);
    const [search, setSearch] = useState('');
    const scoped = useUnitScope(clients);
    const shown = scoped.filter((client) =>
        `${client.name} ${client.email ?? ''} ${client.phone ?? ''}`.toLowerCase().includes(search.toLowerCase()),
    );

    return (
        <AppLayout>
            <PageHeader
                title="Clients"
                description="Everyone the company invoices, with their contact details and credit terms."
                actions={
                    can.create && (
                        <Button variant="primary" icon={<Plus size={16} />} onClick={() => setAdding(true)}>
                            Add client
                        </Button>
                    )
                }
            />
            <Panel flush>
                <FilterBar count={`${shown.length} clients`}>
                    <Input
                        className="max-w-xs"
                        placeholder="Search clients"
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                    />
                </FilterBar>
                {shown.length === 0 ? (
                    <Empty title={scoped.length === 0 ? 'No clients yet' : 'No clients match'}>
                        {scoped.length === 0
                            ? 'Add a client before drafting their first invoice or quote.'
                            : 'Try another search.'}
                    </Empty>
                ) : (
                    <Table head={['Client', 'Unit', 'Phone', 'Credit days', '']}>
                        {shown.map((client) => (
                            <tr key={client.id}>
                                <td>
                                    <Link
                                        href={`/sales/clients/${client.id}`}
                                        className="font-medium text-[var(--unit)] hover:underline"
                                    >
                                        {client.name}
                                    </Link>
                                    <div className="text-xs text-muted">{client.email ?? 'No email'}</div>
                                </td>
                                <td>
                                    <UnitTag unit={units.find((unit) => unit.id === client.business_unit_id)} />
                                </td>
                                <td>{client.phone ?? '—'}</td>
                                <td>{client.credit_days}</td>
                                <td>{!client.is_active && <Badge>Inactive</Badge>}</td>
                            </tr>
                        ))}
                    </Table>
                )}
            </Panel>
            <PartyForm
                open={adding}
                onClose={() => setAdding(false)}
                kind="client"
                action="/sales/clients"
                method="post"
                units={units}
            />
        </AppLayout>
    );
}
