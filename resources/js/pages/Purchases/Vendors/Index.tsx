import { Plus } from 'lucide-react';
import { useState } from 'react';

import PartyForm from '@/components/accounting/PartyForm';
import { Badge, Button, Empty, FilterBar, Input, PageHeader, Panel, Table } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Abilities, Vendor } from '@/types/accounting';

export default function VendorsIndex({ vendors, can }: { vendors: Vendor[]; can: Abilities }) {
    const [adding, setAdding] = useState(false);
    const [editing, setEditing] = useState<Vendor | null>(null);
    const [search, setSearch] = useState('');
    const shown = vendors.filter((vendor) =>
        `${vendor.name} ${vendor.email ?? ''} ${vendor.phone ?? ''}`.toLowerCase().includes(search.toLowerCase()),
    );
    return (
        <AppLayout>
            <PageHeader
                title="Vendors"
                description="Suppliers both units buy from, with their credit terms and currency."
                actions={
                    can.create && (
                        <Button variant="primary" icon={<Plus size={16} />} onClick={() => setAdding(true)}>
                            Add vendor
                        </Button>
                    )
                }
            />
            <Panel flush>
                <FilterBar count={`${shown.length} vendors`}>
                    <Input
                        className="max-w-xs"
                        placeholder="Search vendors"
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                    />
                </FilterBar>
                {shown.length === 0 ? (
                    <Empty title={vendors.length === 0 ? 'No vendors yet' : 'No vendors match'}>
                        {vendors.length === 0
                            ? 'Add a vendor before recording their first bill.'
                            : 'Try another search.'}
                    </Empty>
                ) : (
                    <Table head={['Vendor', 'Phone', 'Credit days', 'Currency', '']}>
                        {shown.map((vendor) => (
                            <tr key={vendor.id}>
                                <td>
                                    {can.create ? (
                                        <button
                                            type="button"
                                            className="font-medium text-[var(--unit)] hover:underline"
                                            onClick={() => setEditing(vendor)}
                                        >
                                            {vendor.name}
                                        </button>
                                    ) : (
                                        <span className="font-medium">{vendor.name}</span>
                                    )}
                                    <div className="text-xs text-muted">{vendor.email ?? 'No email'}</div>
                                </td>
                                <td>{vendor.phone ?? '—'}</td>
                                <td>{vendor.credit_days}</td>
                                <td>{vendor.currency}</td>
                                <td>{!vendor.is_active && <Badge>Inactive</Badge>}</td>
                            </tr>
                        ))}
                    </Table>
                )}
            </Panel>
            <PartyForm
                open={adding}
                onClose={() => setAdding(false)}
                kind="vendor"
                action="/purchases/vendors"
                method="post"
            />
            {editing && (
                <PartyForm
                    key={editing.id}
                    open
                    onClose={() => setEditing(null)}
                    kind="vendor"
                    action={`/purchases/vendors/${editing.id}`}
                    method="patch"
                    party={editing}
                />
            )}
        </AppLayout>
    );
}
