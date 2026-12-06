import { Link, router, useForm } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { useState } from 'react';

import {
    Cents,
    FieldGrid,
    FormErrors,
    LocationOptions,
    Pager,
    UnitOptions,
    nameOf,
    toCents,
    toId,
    useDefaultUnit,
} from '@/components/accounting/kit';
import SalesLines, { blankSalesLine, salesLinesPayload, type SalesLine } from '@/components/accounting/SalesLines';
import { invoiceTabs, invoiceTypes } from '@/components/accounting/salesTabs';
import {
    Button,
    Empty,
    Field,
    FilterBar,
    Input,
    Modal,
    PageHeader,
    Panel,
    Select,
    StatusBadge,
    Table,
    Tabs,
    Textarea,
} from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Abilities, AccountOption, Client, Invoice, Paginated, Place, Unit } from '@/types/accounting';

interface Props {
    invoices: Paginated<Invoice>;
    clients: Client[];
    units: Unit[];
    locations: Place[];
    accounts: AccountOption[];
    can: Abilities;
}

const statusFilters = [
    { value: '', label: 'All statuses' },
    { value: 'draft', label: 'Draft' },
    { value: 'issued', label: 'Issued' },
    { value: 'partially_paid', label: 'Partly paid' },
    { value: 'paid', label: 'Paid' },
    { value: 'void', label: 'Void' },
];

export default function InvoicesIndex({ invoices, clients, units, locations, accounts, can }: Props) {
    const [adding, setAdding] = useState(false);
    const params = new URLSearchParams(typeof window === 'undefined' ? '' : window.location.search);
    const filter = (key: string, value: string) => {
        const next = Object.fromEntries(params);
        if (value) next[key] = value;
        else delete next[key];
        delete next.page;
        router.get('/sales/invoices', next, { preserveState: true, replace: true });
    };

    return (
        <AppLayout>
            <PageHeader
                title="Invoices"
                description="Invoices to clients, from draft to paid. Issuing an invoice posts it to the ledger."
                actions={
                    can.create && (
                        <Button variant="primary" icon={<Plus size={16} />} onClick={() => setAdding(true)}>
                            New invoice
                        </Button>
                    )
                }
            />
            <Tabs value="invoices" items={invoiceTabs} />

            <Panel flush>
                <FilterBar count={`${invoices.total} invoices`}>
                    <Select
                        className="max-w-48"
                        value={params.get('status') ?? ''}
                        onChange={(e) => filter('status', e.target.value)}
                    >
                        {statusFilters.map((status) => (
                            <option key={status.value} value={status.value}>
                                {status.label}
                            </option>
                        ))}
                    </Select>
                    <Select
                        className="max-w-64"
                        value={params.get('client_id') ?? ''}
                        onChange={(e) => filter('client_id', e.target.value)}
                    >
                        <option value="">All clients</option>
                        {clients.map((client) => (
                            <option key={client.id} value={client.id}>
                                {client.name}
                            </option>
                        ))}
                    </Select>
                </FilterBar>
                {invoices.data.length === 0 ? (
                    <Empty
                        title="No invoices yet"
                        action={
                            can.create && (
                                <Button variant="primary" onClick={() => setAdding(true)}>
                                    New invoice
                                </Button>
                            )
                        }
                    >
                        Draft an invoice for a client, then issue it to post it to the books.
                    </Empty>
                ) : (
                    <Table>
                        <thead>
                            <tr>
                                <th>Invoice</th>
                                <th>Client</th>
                                <th>Issued</th>
                                <th>Due</th>
                                <th>Status</th>
                                <th className="num">Total</th>
                                <th className="num">Balance due</th>
                            </tr>
                        </thead>
                        <tbody>
                            {invoices.data.map((invoice) => (
                                <tr key={invoice.id}>
                                    <td>
                                        <Link
                                            href={`/sales/invoices/${invoice.id}`}
                                            className="font-medium text-[var(--unit)] hover:underline"
                                        >
                                            {invoice.number ?? 'Draft'}
                                        </Link>
                                        <div className="text-xs text-muted">
                                            {invoiceTypes.find((type) => type.value === invoice.invoice_type)?.label}
                                        </div>
                                    </td>
                                    <td>{nameOf(clients, invoice.client_id)}</td>
                                    <td>{invoice.issued_on}</td>
                                    <td>{invoice.due_on}</td>
                                    <td>
                                        <StatusBadge value={invoice.status} />
                                    </td>
                                    <td className="num">
                                        <Cents value={invoice.total_cents} />
                                    </td>
                                    <td className="num">
                                        <Cents
                                            muted
                                            value={
                                                invoice.status === 'draft' || invoice.status === 'void'
                                                    ? 0
                                                    : invoice.total_cents -
                                                      invoice.paid_cents -
                                                      invoice.credited_cents +
                                                      invoice.refunded_cents
                                            }
                                        />
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                )}
                <Pager
                    page={invoices.current_page}
                    last={invoices.last_page}
                    href={(page) =>
                        `/sales/invoices?${new URLSearchParams({ ...Object.fromEntries(params), page: String(page) })}`
                    }
                />
            </Panel>

            <NewInvoice
                open={adding}
                onClose={() => setAdding(false)}
                clients={clients}
                units={units}
                locations={locations}
                accounts={accounts}
            />
        </AppLayout>
    );
}

function NewInvoice({
    open,
    onClose,
    clients,
    units,
    locations,
    accounts,
}: {
    open: boolean;
    onClose: () => void;
    clients: Client[];
    units: Unit[];
    locations: Place[];
    accounts: AccountOption[];
}) {
    const today = new Date().toISOString().slice(0, 10);
    const form = useForm({
        business_unit_id: useDefaultUnit(units),
        location_id: '',
        client_id: '',
        invoice_type: 'service',
        issued_on: today,
        due_on: '',
        discount: '',
        notes: '',
        lines: [blankSalesLine()] as SalesLine[],
    });
    const errors = form.errors as Record<string, string | undefined>;
    const unitClients = clients.filter(
        (client) => !form.data.business_unit_id || String(client.business_unit_id) === form.data.business_unit_id,
    );

    const submit = () => {
        form.transform((data) => ({
            business_unit_id: toId(data.business_unit_id),
            location_id: toId(data.location_id),
            client_id: toId(data.client_id),
            invoice_type: data.invoice_type,
            issued_on: data.issued_on,
            due_on: data.due_on || null,
            discount_cents: toCents(data.discount),
            notes: data.notes || null,
            lines: salesLinesPayload(data.lines),
        }));
        form.post('/sales/invoices');
    };

    return (
        <Modal
            open={open}
            onClose={onClose}
            title="New invoice"
            wide
            footer={
                <>
                    <Button onClick={onClose}>Cancel</Button>
                    <Button variant="primary" disabled={form.processing} onClick={submit}>
                        Save draft
                    </Button>
                </>
            }
        >
            <div className="space-y-4">
                <FormErrors
                    errors={errors}
                    fields={['business_unit_id', 'location_id', 'client_id', 'invoice_type', 'issued_on', 'due_on']}
                />
                <FieldGrid columns={3}>
                    <Field label="Unit" error={errors.business_unit_id}>
                        <Select
                            value={form.data.business_unit_id}
                            onChange={(e) => form.setData('business_unit_id', e.target.value)}
                        >
                            <UnitOptions units={units} />
                        </Select>
                    </Field>
                    <Field label="Client" error={errors.client_id}>
                        <Select value={form.data.client_id} onChange={(e) => form.setData('client_id', e.target.value)}>
                            <option value="">Choose a client</option>
                            {unitClients.map((client) => (
                                <option key={client.id} value={client.id}>
                                    {client.name}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <Field label="Location" error={errors.location_id}>
                        <Select
                            value={form.data.location_id}
                            onChange={(e) => form.setData('location_id', e.target.value)}
                        >
                            <LocationOptions locations={locations} unit={form.data.business_unit_id} />
                        </Select>
                    </Field>
                    <Field label="Type" error={errors.invoice_type}>
                        <Select
                            value={form.data.invoice_type}
                            onChange={(e) => form.setData('invoice_type', e.target.value)}
                        >
                            {invoiceTypes.map((type) => (
                                <option key={type.value} value={type.value}>
                                    {type.label}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <Field label="Invoice date" error={errors.issued_on}>
                        <Input
                            type="date"
                            value={form.data.issued_on}
                            onChange={(e) => form.setData('issued_on', e.target.value)}
                        />
                    </Field>
                    <Field label="Due date" hint="Leave blank to use the client's credit days." error={errors.due_on}>
                        <Input
                            type="date"
                            value={form.data.due_on}
                            onChange={(e) => form.setData('due_on', e.target.value)}
                        />
                    </Field>
                </FieldGrid>
                <SalesLines
                    lines={form.data.lines}
                    onChange={(lines) => form.setData('lines', lines)}
                    accounts={accounts}
                    unit={form.data.business_unit_id}
                />
                <FieldGrid>
                    <Field label="Discount" hint="Taken off the subtotal before tax.">
                        <Input
                            inputMode="decimal"
                            value={form.data.discount}
                            onChange={(e) => form.setData('discount', e.target.value)}
                            placeholder="0.00"
                        />
                    </Field>
                    <Field label="Notes">
                        <Textarea value={form.data.notes} onChange={(e) => form.setData('notes', e.target.value)} />
                    </Field>
                </FieldGrid>
            </div>
        </Modal>
    );
}
