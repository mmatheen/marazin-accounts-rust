import { router, useForm } from '@inertiajs/react';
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
    UnitOptions,
    nameOf,
    toId,
    useDefaultUnit,
} from '@/components/accounting/kit';
import {
    Badge,
    Button,
    Checkbox,
    Field,
    Input,
    PageHeader,
    Panel,
    Select,
    Table,
    Tabs,
    formatMonth,
} from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Abilities, AccountOption, LedgerPeriod, Place, TaxSetting, Unit } from '@/types/accounting';

interface Props {
    periods: LedgerPeriod[];
    taxes: TaxSetting[];
    units: Unit[];
    locations: Place[];
    accounts: AccountOption[];
    today: string;
    can: Abilities;
}

type View = 'periods' | 'opening' | 'tax';

export default function AccountingSettings(props: Props) {
    const [view, setView] = useState<View>('periods');
    return (
        <AppLayout pageErrorKeys={['month', 'period']}>
            <PageHeader
                title="Accounting settings"
                description="Month and year closes, opening balances, and VAT and SSCL for each unit."
            />
            <Tabs
                value={view}
                onChange={setView}
                items={[
                    { value: 'periods', label: 'Closing periods' },
                    { value: 'opening', label: 'Opening balances' },
                    { value: 'tax', label: 'VAT and SSCL' },
                ]}
            />
            {view === 'periods' && <Periods {...props} />}
            {view === 'opening' && <OpeningBalances {...props} />}
            {view === 'tax' && <Taxes {...props} />}
        </AppLayout>
    );
}

function Periods({ periods, units, today, can }: Props) {
    const form = useForm({ business_unit_id: useDefaultUnit(units), month: `${today.slice(0, 7)}-01` });
    const errors = form.errors as Record<string, string | undefined>;
    const closed = periods.filter((period) => period.closed_at);
    const send = (url: string) => {
        form.transform((data) => ({ business_unit_id: toId(data.business_unit_id), month: data.month }));
        form.post(url, { preserveScroll: true });
    };
    return (
        <div className="space-y-6">
            {can.approve && (
                <Panel title="Close a period">
                    <div className="space-y-3">
                        <p className="text-sm text-muted">
                            Nothing can be posted into a closed month. Closing the year closes all twelve months of the
                            financial year (April to March) that holds the month you pick. Re-opening a month needs
                            approval.
                        </p>
                        <FormErrors errors={errors} fields={['business_unit_id', 'month']} />
                        <div className="flex flex-wrap items-end gap-3">
                            <Field label="Unit" error={errors.business_unit_id}>
                                <Select
                                    className="w-56"
                                    value={form.data.business_unit_id}
                                    onChange={(e) => form.setData('business_unit_id', e.target.value)}
                                >
                                    <UnitOptions units={units} />
                                </Select>
                            </Field>
                            <Field label="Month" error={errors.month}>
                                <Input
                                    type="month"
                                    className="w-44"
                                    value={form.data.month.slice(0, 7)}
                                    onChange={(e) => form.setData('month', `${e.target.value}-01`)}
                                />
                            </Field>
                            <Button
                                variant="primary"
                                disabled={form.processing}
                                onClick={() => send('/accounting/period-closes')}
                            >
                                Close month
                            </Button>
                            <Button disabled={form.processing} onClick={() => send('/accounting/year-end-closes')}>
                                Close financial year
                            </Button>
                        </div>
                    </div>
                </Panel>
            )}
            <Panel title="Closed months" flush>
                <Table head={['Unit', 'Month', 'Closed', '']} empty="No months closed yet.">
                    {closed.map((period) => (
                        <tr key={period.id}>
                            <td>{nameOf(units, period.business_unit_id)}</td>
                            <td>{formatMonth(period.starts_on)}</td>
                            <td>{period.closed_at?.slice(0, 10)}</td>
                            <td className="text-right">
                                {can.create && (
                                    <Button
                                        size="sm"
                                        variant="ghost"
                                        onClick={() =>
                                            router.delete(`/accounting/period-closes/${period.id}`, {
                                                preserveScroll: true,
                                            })
                                        }
                                    >
                                        Ask to re-open
                                    </Button>
                                )}
                            </td>
                        </tr>
                    ))}
                </Table>
            </Panel>
        </div>
    );
}

function OpeningBalances({ units, locations, accounts, can }: Props) {
    const form = useForm({
        business_unit_id: useDefaultUnit(units),
        location_id: '',
        as_of: '2026-03-31',
        lines: [blankJournalLine(), blankJournalLine()] as JournalLineDraft[],
    });
    const errors = form.errors as Record<string, string | undefined>;
    if (!can.approve) {
        return (
            <Panel>
                <p className="text-sm text-muted">Only the Head of Finance can post opening balances.</p>
            </Panel>
        );
    }
    return (
        <Panel title="Post opening balances">
            <div className="space-y-4">
                <p className="text-sm text-muted">
                    Balances brought over from the old books, as at the day before the first month kept here. Any
                    difference between debits and credits goes to opening balance equity.
                </p>
                <FormErrors errors={errors} fields={['business_unit_id', 'location_id', 'as_of']} />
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
                    <Field label="As at" error={errors.as_of}>
                        <Input
                            type="date"
                            value={form.data.as_of}
                            onChange={(e) => form.setData('as_of', e.target.value)}
                        />
                    </Field>
                </FieldGrid>
                <JournalLines
                    lines={form.data.lines}
                    onChange={(lines) => form.setData('lines', lines)}
                    accounts={accounts}
                    unit={form.data.business_unit_id}
                />
                <div className="flex justify-end">
                    <Button
                        variant="primary"
                        disabled={form.processing}
                        onClick={() => {
                            form.transform((data) => ({
                                business_unit_id: toId(data.business_unit_id),
                                location_id: toId(data.location_id),
                                as_of: data.as_of,
                                lines: journalLinesPayload(data.lines, false),
                            }));
                            form.post('/accounting/opening-balances', {
                                preserveScroll: true,
                                onSuccess: () => form.reset('lines'),
                            });
                        }}
                    >
                        Post opening balances
                    </Button>
                </div>
            </div>
        </Panel>
    );
}

function Taxes({ taxes, units, can }: Props) {
    return (
        <div className="grid gap-6 md:grid-cols-2">
            {taxes.map((tax) => (
                <TaxCard
                    key={tax.id}
                    tax={tax}
                    unit={units.find((unit) => unit.id === tax.business_unit_id)}
                    canEdit={can.approve}
                />
            ))}
        </div>
    );
}

function TaxCard({ tax, unit, canEdit }: { tax: TaxSetting; unit?: Unit; canEdit: boolean }) {
    const form = useForm({
        vat_enabled: tax.vat_enabled,
        vat_rate: String(Number(tax.vat_rate) * 100),
        sscl_enabled: tax.sscl_enabled,
        sscl_rate: String(Number(tax.sscl_rate) * 100),
        vat_number: tax.vat_number ?? '',
    });
    const errors = form.errors as Record<string, string | undefined>;
    return (
        <Panel
            title={unit?.name ?? `Unit #${tax.business_unit_id}`}
            actions={
                tax.vat_enabled || tax.sscl_enabled ? (
                    <Badge tone="info">Charging tax</Badge>
                ) : (
                    <Badge>Not registered</Badge>
                )
            }
        >
            <div className="space-y-4">
                <p className="text-sm text-muted">
                    New draft invoices pick up a change; issued invoices keep the tax they were issued with.
                </p>
                <div className="flex items-end gap-3">
                    <Checkbox
                        label="Charge VAT"
                        disabled={!canEdit}
                        checked={form.data.vat_enabled}
                        onChange={(e) => form.setData('vat_enabled', e.target.checked)}
                    />
                    <Field label="Rate %" error={errors.vat_rate} className="w-24">
                        <Input
                            disabled={!canEdit}
                            inputMode="decimal"
                            value={form.data.vat_rate}
                            onChange={(e) => form.setData('vat_rate', e.target.value)}
                        />
                    </Field>
                </div>
                <div className="flex items-end gap-3">
                    <Checkbox
                        label="Charge SSCL"
                        disabled={!canEdit}
                        checked={form.data.sscl_enabled}
                        onChange={(e) => form.setData('sscl_enabled', e.target.checked)}
                    />
                    <Field label="Rate %" error={errors.sscl_rate} className="w-24">
                        <Input
                            disabled={!canEdit}
                            inputMode="decimal"
                            value={form.data.sscl_rate}
                            onChange={(e) => form.setData('sscl_rate', e.target.value)}
                        />
                    </Field>
                </div>
                <Field label="VAT registration number" error={errors.vat_number}>
                    <Input
                        disabled={!canEdit}
                        value={form.data.vat_number}
                        onChange={(e) => form.setData('vat_number', e.target.value)}
                    />
                </Field>
                {canEdit && (
                    <div className="flex justify-end">
                        <Button
                            disabled={form.processing || !form.isDirty}
                            onClick={() => {
                                form.transform((data) => ({
                                    vat_enabled: data.vat_enabled,
                                    vat_rate: String(Number(data.vat_rate || 0) / 100),
                                    sscl_enabled: data.sscl_enabled,
                                    sscl_rate: String(Number(data.sscl_rate || 0) / 100),
                                    vat_number: data.vat_number || null,
                                }));
                                form.patch(`/accounting/tax-settings/${tax.business_unit_id}`, {
                                    preserveScroll: true,
                                });
                            }}
                        >
                            Save
                        </Button>
                    </div>
                )}
            </div>
        </Panel>
    );
}
