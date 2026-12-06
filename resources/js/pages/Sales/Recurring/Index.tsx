import { router, useForm } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { useState } from 'react';

import {
    Cents,
    FieldGrid,
    FormErrors,
    LocationOptions,
    UnitOptions,
    nameOf,
    toId,
    useDefaultUnit,
    useUnitScope,
} from '@/components/accounting/kit';
import SalesLines, { blankSalesLine, salesLinesPayload, type SalesLine } from '@/components/accounting/SalesLines';
import {
    Badge,
    Button,
    Checkbox,
    Empty,
    Field,
    Input,
    Modal,
    PageHeader,
    Panel,
    Select,
    Table,
    humanize,
} from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Abilities, AccountOption, Client, Place, RecurringInvoice, Unit } from '@/types/accounting';

interface Props {
    schedules: RecurringInvoice[];
    clients: Client[];
    units: Unit[];
    locations: Place[];
    accounts: AccountOption[];
    today: string;
    can: Abilities;
}

export default function RecurringIndex({ schedules, clients, units, locations, accounts, today, can }: Props) {
    const [adding, setAdding] = useState(false);
    const shown = useUnitScope(schedules);
    const toggle = (schedule: RecurringInvoice) =>
        router.patch(
            `/sales/recurring-invoices/${schedule.id}`,
            { is_active: !schedule.is_active },
            { preserveScroll: true },
        );

    return (
        <AppLayout>
            <PageHeader
                title="Recurring invoices"
                description="Invoices raised on a schedule, such as monthly retainers. Each run makes a draft or issues it straight away."
                actions={
                    can.create && (
                        <Button variant="primary" icon={<Plus size={16} />} onClick={() => setAdding(true)}>
                            New schedule
                        </Button>
                    )
                }
            />
            <Panel flush>
                {shown.length === 0 ? (
                    <Empty title="No recurring invoices yet">
                        Set one up for a client you bill on a regular cycle.
                    </Empty>
                ) : (
                    <Table head={['Schedule', 'Client', 'Every', 'Next run', 'Ends', 'Amount', 'Status', '']}>
                        {shown.map((schedule) => (
                            <tr key={schedule.id}>
                                <td>
                                    <span className="font-medium">{schedule.name}</span>
                                    <div className="text-xs text-muted">
                                        {schedule.auto_issue ? 'Issued automatically' : 'Saved as a draft'}
                                    </div>
                                </td>
                                <td>{nameOf(clients, schedule.client_id)}</td>
                                <td>{humanize(schedule.frequency)}</td>
                                <td>{schedule.next_run_on}</td>
                                <td>{schedule.ends_on ?? 'No end'}</td>
                                <td className="num">
                                    <Cents
                                        value={schedule.lines.reduce(
                                            (sum, line) =>
                                                sum + Math.round(Number(line.quantity) * line.unit_price_cents),
                                            0,
                                        )}
                                    />
                                </td>
                                <td>{schedule.is_active ? <Badge tone="ok">Active</Badge> : <Badge>Paused</Badge>}</td>
                                <td className="text-right">
                                    {can.create && (
                                        <Button size="sm" variant="ghost" onClick={() => toggle(schedule)}>
                                            {schedule.is_active ? 'Pause' : 'Resume'}
                                        </Button>
                                    )}
                                </td>
                            </tr>
                        ))}
                    </Table>
                )}
            </Panel>
            <NewSchedule
                open={adding}
                onClose={() => setAdding(false)}
                clients={clients}
                units={units}
                locations={locations}
                accounts={accounts}
                today={today}
            />
        </AppLayout>
    );
}

function NewSchedule({
    open,
    onClose,
    clients,
    units,
    locations,
    accounts,
    today,
}: {
    open: boolean;
    onClose: () => void;
    clients: Client[];
    units: Unit[];
    locations: Place[];
    accounts: AccountOption[];
    today: string;
}) {
    const form = useForm({
        business_unit_id: useDefaultUnit(units),
        location_id: '',
        client_id: '',
        name: '',
        frequency: 'monthly',
        next_run_on: today,
        ends_on: '',
        auto_issue: false,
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
            name: data.name,
            frequency: data.frequency,
            next_run_on: data.next_run_on,
            ends_on: data.ends_on || null,
            auto_issue: data.auto_issue,
            lines: salesLinesPayload(data.lines),
        }));
        form.post('/sales/recurring-invoices', {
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
            title="New recurring invoice"
            wide
            footer={
                <>
                    <Button onClick={onClose}>Cancel</Button>
                    <Button variant="primary" disabled={form.processing} onClick={submit}>
                        Save schedule
                    </Button>
                </>
            }
        >
            <div className="space-y-4">
                <FormErrors
                    errors={errors}
                    fields={['business_unit_id', 'location_id', 'client_id', 'name', 'next_run_on', 'ends_on']}
                />
                <FieldGrid columns={3}>
                    <Field label="Name" error={errors.name}>
                        <Input
                            value={form.data.name}
                            onChange={(e) => form.setData('name', e.target.value)}
                            placeholder="Monthly retainer"
                        />
                    </Field>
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
                    <Field label="Every">
                        <Select value={form.data.frequency} onChange={(e) => form.setData('frequency', e.target.value)}>
                            <option value="monthly">Month</option>
                            <option value="quarterly">Quarter</option>
                            <option value="yearly">Year</option>
                        </Select>
                    </Field>
                    <Field label="First invoice on" error={errors.next_run_on}>
                        <Input
                            type="date"
                            value={form.data.next_run_on}
                            onChange={(e) => form.setData('next_run_on', e.target.value)}
                        />
                    </Field>
                    <Field label="Ends on" hint="Leave blank to keep going." error={errors.ends_on}>
                        <Input
                            type="date"
                            value={form.data.ends_on}
                            onChange={(e) => form.setData('ends_on', e.target.value)}
                        />
                    </Field>
                </FieldGrid>
                <SalesLines
                    lines={form.data.lines}
                    onChange={(lines) => form.setData('lines', lines)}
                    accounts={accounts}
                    unit={form.data.business_unit_id}
                />
                <Checkbox
                    label="Issue each invoice automatically instead of saving a draft"
                    checked={form.data.auto_issue}
                    onChange={(e) => form.setData('auto_issue', e.target.checked)}
                />
            </div>
        </Modal>
    );
}
