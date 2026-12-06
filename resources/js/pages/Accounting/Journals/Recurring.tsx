import { router, useForm } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { useState } from 'react';

import JournalLines, {
    blankJournalLine,
    journalLinesPayload,
    type JournalLineDraft,
} from '@/components/accounting/JournalLines';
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
import { journalTabs } from '@/components/accounting/salesTabs';
import {
    Button,
    Empty,
    Field,
    Input,
    Modal,
    PageHeader,
    Panel,
    Select,
    StatusBadge,
    Table,
    Tabs,
    Textarea,
    humanize,
} from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Abilities, AccountOption, CostCentreOption, Place, RecurringJournal, Unit } from '@/types/accounting';

interface Props {
    schedules: RecurringJournal[];
    units: Unit[];
    locations: Place[];
    accounts: AccountOption[];
    cost_centres: CostCentreOption[];
    today: string;
    can: Abilities;
}

export default function RecurringJournals({ schedules, units, locations, accounts, cost_centres, today, can }: Props) {
    const [adding, setAdding] = useState(false);
    const shown = useUnitScope(schedules);
    const setStatus = (schedule: RecurringJournal, status: RecurringJournal['status']) =>
        router.patch(`/accounting/recurring-journals/${schedule.id}`, { status }, { preserveScroll: true });

    return (
        <AppLayout>
            <PageHeader
                title="Journals"
                description="Journals that post on a schedule, such as monthly depreciation or rent accruals. Each is approved once."
                actions={
                    can.create && (
                        <Button variant="primary" icon={<Plus size={16} />} onClick={() => setAdding(true)}>
                            New recurring journal
                        </Button>
                    )
                }
            />
            <Tabs value="recurring" items={journalTabs} />
            <Panel flush>
                {shown.length === 0 ? (
                    <Empty title="No recurring journals yet">
                        Set one up for an entry you post every month, quarter or year.
                    </Empty>
                ) : (
                    <Table head={['Memo', 'Unit', 'Every', 'Next run', 'Ends', 'Amount', 'Status', '']}>
                        {shown.map((schedule) => (
                            <tr key={schedule.id}>
                                <td className="max-w-[36ch] truncate font-medium">{schedule.memo}</td>
                                <td>{nameOf(units, schedule.business_unit_id)}</td>
                                <td>{humanize(schedule.frequency)}</td>
                                <td>{schedule.next_run_on}</td>
                                <td>{schedule.ends_on ?? 'No end'}</td>
                                <td className="num">
                                    <Cents value={schedule.lines.reduce((sum, line) => sum + line.debit_cents, 0)} />
                                </td>
                                <td>
                                    <StatusBadge value={schedule.status} />
                                </td>
                                <td className="text-right whitespace-nowrap">
                                    {can.create && schedule.status === 'active' && (
                                        <Button size="sm" variant="ghost" onClick={() => setStatus(schedule, 'paused')}>
                                            Pause
                                        </Button>
                                    )}
                                    {can.create && schedule.status === 'paused' && (
                                        <Button size="sm" variant="ghost" onClick={() => setStatus(schedule, 'active')}>
                                            Resume
                                        </Button>
                                    )}
                                    {can.create && (schedule.status === 'active' || schedule.status === 'paused') && (
                                        <Button size="sm" variant="ghost" onClick={() => setStatus(schedule, 'ended')}>
                                            End
                                        </Button>
                                    )}
                                </td>
                            </tr>
                        ))}
                    </Table>
                )}
            </Panel>
            <NewRecurring
                open={adding}
                onClose={() => setAdding(false)}
                units={units}
                locations={locations}
                accounts={accounts}
                centres={cost_centres}
                today={today}
            />
        </AppLayout>
    );
}

function NewRecurring({
    open,
    onClose,
    units,
    locations,
    accounts,
    centres,
    today,
}: {
    open: boolean;
    onClose: () => void;
    units: Unit[];
    locations: Place[];
    accounts: AccountOption[];
    centres: CostCentreOption[];
    today: string;
}) {
    const form = useForm({
        business_unit_id: useDefaultUnit(units),
        location_id: '',
        memo: '',
        basis: 'both',
        frequency: 'monthly',
        starts_on: today,
        ends_on: '',
        lines: [blankJournalLine(), blankJournalLine()] as JournalLineDraft[],
    });
    const errors = form.errors as Record<string, string | undefined>;
    const submit = () => {
        form.transform((data) => ({
            business_unit_id: toId(data.business_unit_id),
            location_id: toId(data.location_id),
            memo: data.memo,
            basis: data.basis,
            frequency: data.frequency,
            starts_on: data.starts_on,
            ends_on: data.ends_on || null,
            lines: journalLinesPayload(data.lines),
        }));
        form.post('/accounting/recurring-journals', {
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
            title="New recurring journal"
            wide
            footer={
                <>
                    <Button onClick={onClose}>Cancel</Button>
                    <Button variant="primary" disabled={form.processing} onClick={submit}>
                        Save and send for approval
                    </Button>
                </>
            }
        >
            <div className="space-y-4">
                <FormErrors
                    errors={errors}
                    fields={['business_unit_id', 'location_id', 'memo', 'starts_on', 'ends_on']}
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
                    <Field label="Location" error={errors.location_id}>
                        <Select
                            value={form.data.location_id}
                            onChange={(e) => form.setData('location_id', e.target.value)}
                        >
                            <LocationOptions locations={locations} unit={form.data.business_unit_id} />
                        </Select>
                    </Field>
                    <Field label="Basis">
                        <Select value={form.data.basis} onChange={(e) => form.setData('basis', e.target.value)}>
                            <option value="both">Accrual and cash</option>
                            <option value="accrual">Accrual only</option>
                            <option value="cash">Cash only</option>
                        </Select>
                    </Field>
                    <Field label="Every">
                        <Select value={form.data.frequency} onChange={(e) => form.setData('frequency', e.target.value)}>
                            <option value="monthly">Month</option>
                            <option value="quarterly">Quarter</option>
                            <option value="yearly">Year</option>
                        </Select>
                    </Field>
                    <Field label="First posting on" error={errors.starts_on}>
                        <Input
                            type="date"
                            value={form.data.starts_on}
                            onChange={(e) => form.setData('starts_on', e.target.value)}
                        />
                    </Field>
                    <Field label="Ends on" error={errors.ends_on}>
                        <Input
                            type="date"
                            value={form.data.ends_on}
                            onChange={(e) => form.setData('ends_on', e.target.value)}
                        />
                    </Field>
                </FieldGrid>
                <Field label="Memo" error={errors.memo}>
                    <Textarea value={form.data.memo} onChange={(e) => form.setData('memo', e.target.value)} />
                </Field>
                <JournalLines
                    lines={form.data.lines}
                    onChange={(lines) => form.setData('lines', lines)}
                    accounts={accounts}
                    centres={centres}
                    unit={form.data.business_unit_id}
                />
            </div>
        </Modal>
    );
}
