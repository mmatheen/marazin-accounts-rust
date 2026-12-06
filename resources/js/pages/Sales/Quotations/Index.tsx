import { router, useForm } from '@inertiajs/react';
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
import {
    Button,
    Empty,
    Field,
    FilterBar,
    Input,
    Modal,
    PageHeader,
    Panel,
    StatusBadge,
    Table,
    Textarea,
    Select,
} from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Abilities, AccountOption, Client, Paginated, Place, Quotation, Unit } from '@/types/accounting';

interface Props {
    quotations: Paginated<Quotation>;
    clients: Client[];
    units: Unit[];
    locations: Place[];
    accounts: AccountOption[];
    today: string;
    can: Abilities;
}

export default function QuotationsIndex({ quotations, clients, units, locations, accounts, today, can }: Props) {
    const [adding, setAdding] = useState(false);
    const [converting, setConverting] = useState<Quotation | null>(null);

    return (
        <AppLayout>
            <PageHeader
                title="Quotes"
                description="Price quotes for clients. An approved quote becomes a draft invoice in one step."
                actions={
                    can.create && (
                        <Button variant="primary" icon={<Plus size={16} />} onClick={() => setAdding(true)}>
                            New quote
                        </Button>
                    )
                }
            />
            <Panel flush>
                <FilterBar count={`${quotations.total} quotes`} />
                {quotations.data.length === 0 ? (
                    <Empty title="No quotes yet">
                        Write a quote, send it for approval, then turn it into an invoice.
                    </Empty>
                ) : (
                    <Table head={['Quote', 'Client', 'Date', 'Valid until', 'Status', 'Total', '']}>
                        {quotations.data.map((quotation) => (
                            <tr key={quotation.id}>
                                <td>
                                    <span className="font-medium">{quotation.number}</span>
                                    {quotation.project_name && (
                                        <div className="text-xs text-muted">{quotation.project_name}</div>
                                    )}
                                </td>
                                <td>{nameOf(clients, quotation.client_id)}</td>
                                <td>{quotation.issued_on}</td>
                                <td>{quotation.valid_until ?? '—'}</td>
                                <td>
                                    <StatusBadge value={quotation.status} />
                                </td>
                                <td className="num">
                                    <Cents value={quotation.total_cents} />
                                </td>
                                <td className="text-right">
                                    {can.create && quotation.status === 'draft' && (
                                        <Button
                                            size="sm"
                                            onClick={() =>
                                                router.post(
                                                    `/sales/quotes/${quotation.id}/submission`,
                                                    {},
                                                    { preserveScroll: true },
                                                )
                                            }
                                        >
                                            Send for approval
                                        </Button>
                                    )}
                                    {can.create && quotation.status === 'approved' && (
                                        <Button size="sm" onClick={() => setConverting(quotation)}>
                                            Make invoice
                                        </Button>
                                    )}
                                </td>
                            </tr>
                        ))}
                    </Table>
                )}
                <Pager
                    page={quotations.current_page}
                    last={quotations.last_page}
                    href={(page) => `/sales/quotes?page=${page}`}
                />
            </Panel>
            <NewQuote
                open={adding}
                onClose={() => setAdding(false)}
                clients={clients}
                units={units}
                accounts={accounts}
                today={today}
            />
            {converting && (
                <Convert
                    quotation={converting}
                    onClose={() => setConverting(null)}
                    locations={locations}
                    today={today}
                />
            )}
        </AppLayout>
    );
}

function NewQuote({
    open,
    onClose,
    clients,
    units,
    accounts,
    today,
}: {
    open: boolean;
    onClose: () => void;
    clients: Client[];
    units: Unit[];
    accounts: AccountOption[];
    today: string;
}) {
    const form = useForm({
        business_unit_id: useDefaultUnit(units),
        client_id: '',
        issued_on: today,
        valid_until: '',
        project_name: '',
        notes: '',
        discount: '',
        lines: [blankSalesLine()] as SalesLine[],
    });
    const errors = form.errors as Record<string, string | undefined>;
    const unitClients = clients.filter(
        (client) => !form.data.business_unit_id || String(client.business_unit_id) === form.data.business_unit_id,
    );
    const submit = () => {
        form.transform((data) => ({
            business_unit_id: toId(data.business_unit_id),
            client_id: toId(data.client_id),
            issued_on: data.issued_on,
            valid_until: data.valid_until || null,
            project_name: data.project_name || null,
            notes: data.notes || null,
            discount_cents: toCents(data.discount),
            lines: salesLinesPayload(data.lines),
        }));
        form.post('/sales/quotes', {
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
            title="New quote"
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
                <FormErrors errors={errors} fields={['business_unit_id', 'client_id', 'issued_on', 'valid_until']} />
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
                    <Field label="Project">
                        <Input
                            value={form.data.project_name}
                            onChange={(e) => form.setData('project_name', e.target.value)}
                        />
                    </Field>
                    <Field label="Quote date" error={errors.issued_on}>
                        <Input
                            type="date"
                            value={form.data.issued_on}
                            onChange={(e) => form.setData('issued_on', e.target.value)}
                        />
                    </Field>
                    <Field label="Valid until" error={errors.valid_until}>
                        <Input
                            type="date"
                            value={form.data.valid_until}
                            onChange={(e) => form.setData('valid_until', e.target.value)}
                        />
                    </Field>
                    <Field label="Discount">
                        <Input
                            inputMode="decimal"
                            value={form.data.discount}
                            onChange={(e) => form.setData('discount', e.target.value)}
                            placeholder="0.00"
                        />
                    </Field>
                </FieldGrid>
                <SalesLines
                    lines={form.data.lines}
                    onChange={(lines) => form.setData('lines', lines)}
                    accounts={accounts}
                    unit={form.data.business_unit_id}
                />
                <Field label="Notes">
                    <Textarea value={form.data.notes} onChange={(e) => form.setData('notes', e.target.value)} />
                </Field>
            </div>
        </Modal>
    );
}

function Convert({
    quotation,
    onClose,
    locations,
    today,
}: {
    quotation: Quotation;
    onClose: () => void;
    locations: Place[];
    today: string;
}) {
    const form = useForm({ location_id: '', issued_on: today });
    const errors = form.errors as Record<string, string | undefined>;
    return (
        <Modal
            open
            onClose={onClose}
            title={`Make an invoice from ${quotation.number}`}
            footer={
                <>
                    <Button onClick={onClose}>Cancel</Button>
                    <Button
                        variant="primary"
                        disabled={form.processing}
                        onClick={() => {
                            form.transform((data) => ({
                                location_id: toId(data.location_id),
                                issued_on: data.issued_on,
                            }));
                            form.post(`/sales/quotes/${quotation.id}/conversion`);
                        }}
                    >
                        Make draft invoice
                    </Button>
                </>
            }
        >
            <div className="space-y-4">
                <p className="text-sm text-muted">
                    Copies the quote's lines into a draft invoice you can still change before issuing.
                </p>
                <FieldGrid>
                    <Field label="Location" error={errors.location_id}>
                        <Select
                            value={form.data.location_id}
                            onChange={(e) => form.setData('location_id', e.target.value)}
                        >
                            <LocationOptions locations={locations} unit={String(quotation.business_unit_id)} />
                        </Select>
                    </Field>
                    <Field label="Invoice date" error={errors.issued_on}>
                        <Input
                            type="date"
                            value={form.data.issued_on}
                            onChange={(e) => form.setData('issued_on', e.target.value)}
                        />
                    </Field>
                </FieldGrid>
            </div>
        </Modal>
    );
}
