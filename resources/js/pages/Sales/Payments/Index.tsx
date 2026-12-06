import { Link, useForm } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { useState } from 'react';

import AllocationTable, { allocateOldestFirst } from '@/components/accounting/AllocationTable';
import {
    Cents,
    FieldGrid,
    FormErrors,
    LocationOptions,
    MoneySelect,
    Pager,
    UnitOptions,
    nameOf,
    paymentMethods,
    toCents,
    toId,
    useDefaultUnit,
} from '@/components/accounting/kit';
import { invoiceTabs } from '@/components/accounting/salesTabs';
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
    Table,
    Tabs,
    humanize,
} from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type {
    Abilities,
    Client,
    ClientPayment,
    Invoice,
    MoneyOption,
    Paginated,
    Place,
    Unit,
} from '@/types/accounting';

interface Props {
    payments: Paginated<ClientPayment>;
    open_invoices: Invoice[];
    clients: Client[];
    units: Unit[];
    locations: Place[];
    money: MoneyOption[];
    today: string;
    can: Abilities;
}

export default function PaymentsIndex({
    payments,
    open_invoices,
    clients,
    units,
    locations,
    money,
    today,
    can,
}: Props) {
    const [adding, setAdding] = useState(false);
    return (
        <AppLayout>
            <PageHeader
                title="Invoices"
                description="Money received from clients and the invoices each payment settles."
                actions={
                    can.create && (
                        <Button variant="primary" icon={<Plus size={16} />} onClick={() => setAdding(true)}>
                            Record payment
                        </Button>
                    )
                }
            />
            <Tabs value="payments" items={invoiceTabs} />
            <Panel flush>
                <FilterBar count={`${payments.total} receipts`} />
                {payments.data.length === 0 ? (
                    <Empty title="No payments received yet">
                        Record a payment when a client pays one or more invoices.
                    </Empty>
                ) : (
                    <Table head={['Receipt', 'Client', 'Received', 'Method', 'Reference', 'Amount']}>
                        {payments.data.map((payment) => (
                            <tr key={payment.id}>
                                <td className="font-medium">{payment.number}</td>
                                <td>
                                    <Link
                                        href={`/sales/clients/${payment.client_id}`}
                                        className="text-[var(--unit)] hover:underline"
                                    >
                                        {nameOf(clients, payment.client_id)}
                                    </Link>
                                </td>
                                <td>{payment.received_on}</td>
                                <td>{humanize(payment.method)}</td>
                                <td>{payment.reference ?? '—'}</td>
                                <td className="num">
                                    <Cents value={payment.amount_cents} />
                                </td>
                            </tr>
                        ))}
                    </Table>
                )}
                <Pager
                    page={payments.current_page}
                    last={payments.last_page}
                    href={(page) => `/sales/payments?page=${page}`}
                />
            </Panel>
            <RecordPayment
                open={adding}
                onClose={() => setAdding(false)}
                invoices={open_invoices}
                clients={clients}
                units={units}
                locations={locations}
                money={money}
                today={today}
            />
        </AppLayout>
    );
}

function RecordPayment({
    open,
    onClose,
    invoices,
    clients,
    units,
    locations,
    money,
    today,
}: {
    open: boolean;
    onClose: () => void;
    invoices: Invoice[];
    clients: Client[];
    units: Unit[];
    locations: Place[];
    money: MoneyOption[];
    today: string;
}) {
    const form = useForm({
        business_unit_id: useDefaultUnit(units),
        location_id: '',
        client_id: '',
        account_id: '',
        received_on: today,
        amount: '',
        method: 'bank_transfer',
        reference: '',
        allocations: {} as Record<number, string>,
    });
    const errors = form.errors as Record<string, string | undefined>;
    const unitClients = clients.filter(
        (client) => !form.data.business_unit_id || String(client.business_unit_id) === form.data.business_unit_id,
    );
    const documents = invoices
        .filter((invoice) => String(invoice.client_id) === form.data.client_id)
        .map((invoice) => ({
            id: invoice.id,
            number: invoice.number,
            date: invoice.issued_on,
            due_on: invoice.due_on,
            outstanding_cents:
                invoice.total_cents - invoice.paid_cents - invoice.credited_cents + invoice.refunded_cents,
        }));

    const submit = () => {
        form.transform((data) => ({
            business_unit_id: toId(data.business_unit_id),
            location_id: toId(data.location_id),
            client_id: toId(data.client_id),
            account_id: toId(data.account_id),
            received_on: data.received_on,
            amount_cents: toCents(data.amount),
            method: data.method,
            reference: data.reference || null,
            allocations: Object.entries(data.allocations)
                .map(([invoice_id, amount]) => ({ invoice_id: Number(invoice_id), amount_cents: toCents(amount) }))
                .filter((allocation) => allocation.amount_cents > 0),
        }));
        form.post('/sales/payments', {
            onSuccess: () => {
                form.reset();
                onClose();
            },
        });
    };

    return (
        <Modal
            open={open}
            onClose={onClose}
            title="Record a payment"
            wide
            footer={
                <>
                    <Button onClick={onClose}>Cancel</Button>
                    <Button variant="primary" disabled={form.processing} onClick={submit}>
                        Record payment
                    </Button>
                </>
            }
        >
            <div className="space-y-4">
                <FormErrors
                    errors={errors}
                    fields={[
                        'business_unit_id',
                        'location_id',
                        'client_id',
                        'account_id',
                        'received_on',
                        'amount_cents',
                        'method',
                    ]}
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
                        <Select
                            value={form.data.client_id}
                            onChange={(e) =>
                                form.setData((data) => ({ ...data, client_id: e.target.value, allocations: {} }))
                            }
                        >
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
                    <Field label="Received into" error={errors.account_id}>
                        <MoneySelect
                            money={money}
                            unit={form.data.business_unit_id}
                            value={form.data.account_id}
                            onChange={(value) => form.setData('account_id', value)}
                        />
                    </Field>
                    <Field label="Date received" error={errors.received_on}>
                        <Input
                            type="date"
                            value={form.data.received_on}
                            onChange={(e) => form.setData('received_on', e.target.value)}
                        />
                    </Field>
                    <Field label="Amount received" error={errors.amount_cents}>
                        <Input
                            inputMode="decimal"
                            value={form.data.amount}
                            onChange={(e) =>
                                form.setData((data) => ({
                                    ...data,
                                    amount: e.target.value,
                                    allocations: allocateOldestFirst(documents, toCents(e.target.value)),
                                }))
                            }
                            placeholder="0.00"
                        />
                    </Field>
                    <Field label="Method" error={errors.method}>
                        <Select value={form.data.method} onChange={(e) => form.setData('method', e.target.value)}>
                            {paymentMethods.map((method) => (
                                <option key={method.value} value={method.value}>
                                    {method.label}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <Field label="Reference" hint="Cheque or transfer number.">
                        <Input
                            value={form.data.reference}
                            onChange={(e) => form.setData('reference', e.target.value)}
                        />
                    </Field>
                </FieldGrid>
                <div>
                    <h3 className="mb-2 text-sm font-medium">Invoices this payment settles</h3>
                    <AllocationTable
                        documents={documents}
                        values={form.data.allocations}
                        onChange={(allocations) => form.setData('allocations', allocations)}
                        empty={
                            form.data.client_id
                                ? 'This client has no open invoices.'
                                : 'Choose a client to see their open invoices.'
                        }
                    />
                </div>
            </div>
        </Modal>
    );
}
