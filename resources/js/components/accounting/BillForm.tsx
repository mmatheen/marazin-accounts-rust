import { useForm } from '@inertiajs/react';

import { Button, Field, Input, Modal, Select, Textarea, formatLkr } from '@/components/ui';
import type { AccountOption, CostCentreOption, MoneyOption, Place, Unit, Vendor } from '@/types/accounting';

import {
    AccountOptions,
    AddLineButton,
    CostCentreOptions,
    FieldGrid,
    FormErrors,
    LocationOptions,
    MoneySelect,
    RemoveLineButton,
    UnitOptions,
    replaceAt,
    toCents,
    toId,
    useDefaultUnit,
} from './kit';

interface BillLineDraft {
    description: string;
    account_id: string;
    cost_centre_id: string;
    business_unit_id: string;
    amount: string;
}

const blankLine = (): BillLineDraft => ({
    description: '',
    account_id: '',
    cost_centre_id: '',
    business_unit_id: '',
    amount: '',
});

/** A new vendor bill (paid later) or expense (paid on the spot from a bank account, petty cash or card). */
export default function BillForm({
    open,
    onClose,
    kind,
    vendors,
    units,
    locations,
    accounts,
    cost_centres,
    money,
    today,
}: {
    open: boolean;
    onClose: () => void;
    kind: 'bill' | 'expense';
    vendors: Vendor[];
    units: Unit[];
    locations: Place[];
    accounts: AccountOption[];
    cost_centres: CostCentreOption[];
    money: MoneyOption[];
    today: string;
}) {
    const form = useForm({
        business_unit_id: useDefaultUnit(units),
        location_id: '',
        vendor_id: '',
        vendor_reference: '',
        bill_date: today,
        due_on: '',
        currency: 'LKR',
        exchange_rate: '',
        paid_from_account_id: '',
        notes: '',
        lines: [blankLine()],
    });
    const errors = form.errors as Record<string, string | undefined>;
    const foreign = form.data.currency !== 'LKR';
    const total = form.data.lines.reduce((sum, line) => sum + toCents(line.amount), 0);
    const setLines = (lines: BillLineDraft[]) => form.setData('lines', lines);

    const submit = () => {
        form.transform((data) => ({
            business_unit_id: toId(data.business_unit_id),
            location_id: toId(data.location_id),
            kind,
            vendor_id: toId(data.vendor_id),
            vendor_reference: data.vendor_reference || null,
            bill_date: data.bill_date,
            due_on: kind === 'bill' ? data.due_on || null : null,
            currency: data.currency || 'LKR',
            exchange_rate: foreign ? data.exchange_rate || null : null,
            paid_from_account_id: kind === 'expense' ? toId(data.paid_from_account_id) : null,
            notes: data.notes || null,
            lines: data.lines
                .filter((line) => line.description.trim() !== '')
                .map((line) => ({
                    description: line.description,
                    account_id: toId(line.account_id),
                    cost_centre_id: toId(line.cost_centre_id),
                    business_unit_id: toId(line.business_unit_id),
                    ...(foreign
                        ? { foreign_amount_cents: toCents(line.amount) }
                        : { amount_cents: toCents(line.amount) }),
                })),
        }));
        form.post('/purchases/bills');
    };

    return (
        <Modal
            open={open}
            onClose={onClose}
            title={kind === 'bill' ? 'New bill' : 'New expense'}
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
                <p className="text-sm text-muted">
                    {kind === 'bill'
                        ? 'A supplier invoice to pay later. After saving, attach the bill and send it for approval.'
                        : 'Something already paid from a bank account, petty cash or card. After saving, attach the receipt and send it for approval.'}
                </p>
                <FormErrors
                    errors={errors}
                    fields={[
                        'business_unit_id',
                        'location_id',
                        'vendor_id',
                        'bill_date',
                        'due_on',
                        'currency',
                        'exchange_rate',
                        'paid_from_account_id',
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
                    <Field label="Location" error={errors.location_id}>
                        <Select
                            value={form.data.location_id}
                            onChange={(e) => form.setData('location_id', e.target.value)}
                        >
                            <LocationOptions locations={locations} unit={form.data.business_unit_id} />
                        </Select>
                    </Field>
                    <Field label={kind === 'bill' ? 'Vendor' : 'Vendor (optional)'} error={errors.vendor_id}>
                        <Select value={form.data.vendor_id} onChange={(e) => form.setData('vendor_id', e.target.value)}>
                            <option value="">{kind === 'bill' ? 'Choose a vendor' : 'No vendor'}</option>
                            {vendors
                                .filter((vendor) => vendor.is_active)
                                .map((vendor) => (
                                    <option key={vendor.id} value={vendor.id}>
                                        {vendor.name}
                                    </option>
                                ))}
                        </Select>
                    </Field>
                    <Field label={kind === 'bill' ? 'Bill date' : 'Date paid'} error={errors.bill_date}>
                        <Input
                            type="date"
                            value={form.data.bill_date}
                            onChange={(e) => form.setData('bill_date', e.target.value)}
                        />
                    </Field>
                    {kind === 'bill' ? (
                        <Field
                            label="Due date"
                            hint="Leave blank to use the vendor's credit days."
                            error={errors.due_on}
                        >
                            <Input
                                type="date"
                                value={form.data.due_on}
                                onChange={(e) => form.setData('due_on', e.target.value)}
                            />
                        </Field>
                    ) : (
                        <Field label="Paid from" error={errors.paid_from_account_id}>
                            <MoneySelect
                                money={money}
                                unit={form.data.business_unit_id}
                                value={form.data.paid_from_account_id}
                                onChange={(value) => form.setData('paid_from_account_id', value)}
                            />
                        </Field>
                    )}
                    <Field label="Vendor's reference" hint="Their invoice or receipt number.">
                        <Input
                            value={form.data.vendor_reference}
                            onChange={(e) => form.setData('vendor_reference', e.target.value)}
                        />
                    </Field>
                    <Field label="Currency" error={errors.currency}>
                        <Input
                            maxLength={3}
                            value={form.data.currency}
                            onChange={(e) => form.setData('currency', e.target.value.toUpperCase())}
                        />
                    </Field>
                    {foreign && (
                        <Field label={`Rupees per ${form.data.currency}`} error={errors.exchange_rate}>
                            <Input
                                inputMode="decimal"
                                value={form.data.exchange_rate}
                                onChange={(e) => form.setData('exchange_rate', e.target.value)}
                            />
                        </Field>
                    )}
                </FieldGrid>

                <div className="overflow-x-auto">
                    <table className="w-full text-sm">
                        <thead className="text-left text-[12.5px] text-muted">
                            <tr>
                                <th className="pb-1 font-medium">Description</th>
                                <th className="w-56 pb-1 font-medium">Expense account</th>
                                <th className="w-44 pb-1 font-medium">Cost centre</th>
                                <th className="w-40 pb-1 font-medium">Charged to</th>
                                <th className="w-32 pb-1 font-medium">
                                    Amount{foreign ? ` (${form.data.currency})` : ''}
                                </th>
                                <th className="w-10" />
                            </tr>
                        </thead>
                        <tbody>
                            {form.data.lines.map((line, index) => (
                                <tr key={index}>
                                    <td className="py-1 pr-2">
                                        <Input
                                            value={line.description}
                                            onChange={(e) =>
                                                setLines(
                                                    replaceAt(form.data.lines, index, { description: e.target.value }),
                                                )
                                            }
                                        />
                                    </td>
                                    <td className="py-1 pr-2">
                                        <Select
                                            value={line.account_id}
                                            onChange={(e) =>
                                                setLines(
                                                    replaceAt(form.data.lines, index, { account_id: e.target.value }),
                                                )
                                            }
                                        >
                                            <AccountOptions accounts={accounts} types={['expense', 'asset']} />
                                        </Select>
                                    </td>
                                    <td className="py-1 pr-2">
                                        <Select
                                            value={line.cost_centre_id}
                                            onChange={(e) =>
                                                setLines(
                                                    replaceAt(form.data.lines, index, {
                                                        cost_centre_id: e.target.value,
                                                    }),
                                                )
                                            }
                                        >
                                            <CostCentreOptions
                                                centres={cost_centres}
                                                unit={line.business_unit_id || form.data.business_unit_id}
                                            />
                                        </Select>
                                    </td>
                                    <td className="py-1 pr-2">
                                        <Select
                                            value={line.business_unit_id}
                                            onChange={(e) =>
                                                setLines(
                                                    replaceAt(form.data.lines, index, {
                                                        business_unit_id: e.target.value,
                                                    }),
                                                )
                                            }
                                        >
                                            <option value="">This unit</option>
                                            {units.map((unit) => (
                                                <option key={unit.id} value={unit.id}>
                                                    {unit.name}
                                                </option>
                                            ))}
                                        </Select>
                                    </td>
                                    <td className="py-1 pr-2">
                                        <Input
                                            inputMode="decimal"
                                            value={line.amount}
                                            placeholder="0.00"
                                            onChange={(e) =>
                                                setLines(replaceAt(form.data.lines, index, { amount: e.target.value }))
                                            }
                                        />
                                    </td>
                                    <td className="py-1">
                                        <RemoveLineButton
                                            disabled={form.data.lines.length === 1}
                                            onClick={() => setLines(form.data.lines.filter((_, at) => at !== index))}
                                        />
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
                <div className="flex items-center justify-between">
                    <AddLineButton onClick={() => setLines([...form.data.lines, blankLine()])} />
                    <span className="text-sm text-muted">
                        Total{foreign ? ` (${form.data.currency})` : ''}
                        <span className="ml-2 font-medium text-ink tabular-nums">{formatLkr(total / 100)}</span>
                    </span>
                </div>
                <Field label="Notes">
                    <Textarea value={form.data.notes} onChange={(e) => form.setData('notes', e.target.value)} />
                </Field>
            </div>
        </Modal>
    );
}
