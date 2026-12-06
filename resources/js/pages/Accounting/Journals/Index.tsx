import { Link, router, useForm } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { useState } from 'react';

import JournalLines, {
    blankJournalLine,
    journalLinesPayload,
    type JournalLineDraft,
} from '@/components/accounting/JournalLines';
import {
    FieldGrid,
    FormErrors,
    LocationOptions,
    Pager,
    UnitOptions,
    nameOf,
    toId,
    useDefaultUnit,
} from '@/components/accounting/kit';
import { journalTabs } from '@/components/accounting/salesTabs';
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
    humanize,
} from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type {
    Abilities,
    AccountOption,
    CostCentreOption,
    JournalEntry,
    Paginated,
    Place,
    Unit,
} from '@/types/accounting';

interface Props {
    journals: Paginated<JournalEntry>;
    units: Unit[];
    locations: Place[];
    accounts: AccountOption[];
    cost_centres: CostCentreOption[];
    today: string;
    can: Abilities;
}

const sources = [
    { value: '', label: 'All sources' },
    { value: 'manual_journal', label: 'Manual journals' },
    { value: 'invoice', label: 'Invoices' },
    { value: 'client_payment', label: 'Client payments' },
    { value: 'credit_note', label: 'Credit notes' },
    { value: 'bill', label: 'Bills' },
    { value: 'vendor_payment', label: 'Vendor payments' },
    { value: 'petty_cash_voucher', label: 'Petty cash' },
    { value: 'bank_statement_line', label: 'Bank statement lines' },
    { value: 'recurring_journal', label: 'Recurring journals' },
    { value: 'opening_balance', label: 'Opening balances' },
    { value: 'academy_payment', label: 'Academy fees' },
];

export default function JournalsIndex({ journals, units, locations, accounts, cost_centres, today, can }: Props) {
    const [adding, setAdding] = useState(false);
    const params = new URLSearchParams(typeof window === 'undefined' ? '' : window.location.search);
    const filter = (key: string, value: string) => {
        const next = Object.fromEntries(params);
        if (value) next[key] = value;
        else delete next[key];
        delete next.page;
        router.get('/accounting/journals', next, { preserveState: true, replace: true });
    };

    return (
        <AppLayout>
            <PageHeader
                title="Journals"
                description="Every entry in the general ledger, from invoices, bills, payroll and manual journals."
                actions={
                    can.create && (
                        <Button variant="primary" icon={<Plus size={16} />} onClick={() => setAdding(true)}>
                            New journal
                        </Button>
                    )
                }
            />
            <Tabs value="journals" items={journalTabs} />
            <Panel flush>
                <FilterBar count={`${journals.total} entries`}>
                    <Select
                        className="max-w-52"
                        value={params.get('source_type') ?? ''}
                        onChange={(e) => filter('source_type', e.target.value)}
                    >
                        {sources.map((source) => (
                            <option key={source.value} value={source.value}>
                                {source.label}
                            </option>
                        ))}
                    </Select>
                    <Input
                        type="date"
                        className="w-40"
                        value={params.get('from') ?? ''}
                        onChange={(e) => filter('from', e.target.value)}
                        aria-label="From"
                    />
                    <Input
                        type="date"
                        className="w-40"
                        value={params.get('to') ?? ''}
                        onChange={(e) => filter('to', e.target.value)}
                        aria-label="To"
                    />
                </FilterBar>
                {journals.data.length === 0 ? (
                    <Empty title="No entries yet">
                        Entries appear here as invoices, bills and payroll post, or when you add a manual journal.
                    </Empty>
                ) : (
                    <Table head={['Entry', 'Date', 'Memo', 'Source', 'Unit', 'Status']}>
                        {journals.data.map((journal) => (
                            <tr key={journal.id}>
                                <td>
                                    <Link
                                        href={`/accounting/journals/${journal.id}`}
                                        className="font-medium text-[var(--unit)] hover:underline"
                                    >
                                        {journal.number ?? `Draft #${journal.id}`}
                                    </Link>
                                    {journal.basis !== 'both' && (
                                        <div className="text-xs text-muted">{humanize(journal.basis)} basis</div>
                                    )}
                                </td>
                                <td>{journal.entry_date}</td>
                                <td className="max-w-[40ch] truncate">{journal.memo}</td>
                                <td>{humanize(journal.source_type)}</td>
                                <td>{nameOf(units, journal.business_unit_id)}</td>
                                <td>
                                    <StatusBadge value={journal.status} />
                                </td>
                            </tr>
                        ))}
                    </Table>
                )}
                <Pager
                    page={journals.current_page}
                    last={journals.last_page}
                    href={(page) =>
                        `/accounting/journals?${new URLSearchParams({ ...Object.fromEntries(params), page: String(page) })}`
                    }
                />
            </Panel>
            <NewJournal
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

function NewJournal({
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
        entry_date: today,
        memo: '',
        basis: 'both',
        lines: [blankJournalLine(), blankJournalLine()] as JournalLineDraft[],
    });
    const errors = form.errors as Record<string, string | undefined>;
    const submit = () => {
        form.transform((data) => ({
            business_unit_id: toId(data.business_unit_id),
            location_id: toId(data.location_id),
            entry_date: data.entry_date,
            memo: data.memo,
            basis: data.basis,
            lines: journalLinesPayload(data.lines),
        }));
        form.post('/accounting/journals');
    };
    return (
        <Modal
            open={open}
            onClose={onClose}
            title="New manual journal"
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
                <p className="text-sm text-muted">Manual journals post once approved. Debits must equal credits.</p>
                <FormErrors errors={errors} fields={['business_unit_id', 'location_id', 'entry_date', 'memo']} />
                <FieldGrid columns={4}>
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
                    <Field label="Date" error={errors.entry_date}>
                        <Input
                            type="date"
                            value={form.data.entry_date}
                            onChange={(e) => form.setData('entry_date', e.target.value)}
                        />
                    </Field>
                    <Field label="Basis" hint="Both, unless it only affects one set of books.">
                        <Select value={form.data.basis} onChange={(e) => form.setData('basis', e.target.value)}>
                            <option value="both">Accrual and cash</option>
                            <option value="accrual">Accrual only</option>
                            <option value="cash">Cash only</option>
                        </Select>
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
