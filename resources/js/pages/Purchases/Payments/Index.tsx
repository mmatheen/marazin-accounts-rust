import { useForm } from '@inertiajs/react';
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
import { billTabs } from '@/components/accounting/salesTabs';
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
import type { Abilities, Bill, MoneyOption, Paginated, Place, Unit, Vendor, VendorPayment } from '@/types/accounting';

interface Props {
    payments: Paginated<VendorPayment>;
    open_bills: Bill[];
    vendors: Vendor[];
    units: Unit[];
    locations: Place[];
    money: MoneyOption[];
    today: string;
    can: Abilities;
}

export default function VendorPaymentsIndex({
    payments,
    open_bills,
    vendors,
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
                title="Bills"
                description="Payments made to vendors and the bills each one settled."
                actions={
                    can.create && (
                        <Button variant="primary" icon={<Plus size={16} />} onClick={() => setAdding(true)}>
                            Pay bills
                        </Button>
                    )
                }
            />
            <Tabs value="payments" items={billTabs} />
            <Panel flush>
                <FilterBar count={`${payments.total} payments`} />
                {payments.data.length === 0 ? (
                    <Empty title="No payments made yet">Pay one or more approved bills for a vendor in one go.</Empty>
                ) : (
                    <Table head={['Payment', 'Vendor', 'Paid', 'Method', 'Reference', 'Amount']}>
                        {payments.data.map((payment) => (
                            <tr key={payment.id}>
                                <td className="font-medium">{payment.number}</td>
                                <td>{nameOf(vendors, payment.vendor_id)}</td>
                                <td>{payment.paid_on}</td>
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
                    href={(page) => `/purchases/payments?page=${page}`}
                />
            </Panel>
            <PayBills
                open={adding}
                onClose={() => setAdding(false)}
                bills={open_bills}
                vendors={vendors}
                units={units}
                locations={locations}
                money={money}
                today={today}
            />
        </AppLayout>
    );
}

function PayBills({
    open,
    onClose,
    bills,
    vendors,
    units,
    locations,
    money,
    today,
}: {
    open: boolean;
    onClose: () => void;
    bills: Bill[];
    vendors: Vendor[];
    units: Unit[];
    locations: Place[];
    money: MoneyOption[];
    today: string;
}) {
    const form = useForm({
        business_unit_id: useDefaultUnit(units),
        location_id: '',
        vendor_id: '',
        account_id: '',
        paid_on: today,
        amount: '',
        method: 'bank_transfer',
        reference: '',
        allocations: {} as Record<number, string>,
    });
    const errors = form.errors as Record<string, string | undefined>;
    const documents = bills
        .filter(
            (bill) =>
                String(bill.vendor_id) === form.data.vendor_id &&
                String(bill.business_unit_id) === form.data.business_unit_id,
        )
        .map((bill) => ({
            id: bill.id,
            number: bill.number,
            date: bill.bill_date,
            due_on: bill.due_on,
            outstanding_cents: bill.total_cents - bill.paid_cents - bill.credited_cents,
        }));
    const submit = () => {
        form.transform((data) => ({
            business_unit_id: toId(data.business_unit_id),
            location_id: toId(data.location_id),
            vendor_id: toId(data.vendor_id),
            account_id: toId(data.account_id),
            paid_on: data.paid_on,
            amount_cents: toCents(data.amount),
            method: data.method,
            reference: data.reference || null,
            allocations: Object.entries(data.allocations)
                .map(([bill_id, amount]) => ({ bill_id: Number(bill_id), amount_cents: toCents(amount) }))
                .filter((allocation) => allocation.amount_cents > 0),
        }));
        form.post('/purchases/payments', {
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
            title="Pay bills"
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
                        'vendor_id',
                        'account_id',
                        'paid_on',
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
                    <Field label="Vendor" error={errors.vendor_id}>
                        <Select
                            value={form.data.vendor_id}
                            onChange={(e) =>
                                form.setData((data) => ({ ...data, vendor_id: e.target.value, allocations: {} }))
                            }
                        >
                            <option value="">Choose a vendor</option>
                            {vendors.map((vendor) => (
                                <option key={vendor.id} value={vendor.id}>
                                    {vendor.name}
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
                    <Field label="Paid from" error={errors.account_id}>
                        <MoneySelect
                            money={money}
                            unit={form.data.business_unit_id}
                            value={form.data.account_id}
                            onChange={(value) => form.setData('account_id', value)}
                        />
                    </Field>
                    <Field label="Date paid" error={errors.paid_on}>
                        <Input
                            type="date"
                            value={form.data.paid_on}
                            onChange={(e) => form.setData('paid_on', e.target.value)}
                        />
                    </Field>
                    <Field label="Amount paid" error={errors.amount_cents}>
                        <Input
                            inputMode="decimal"
                            value={form.data.amount}
                            placeholder="0.00"
                            onChange={(e) =>
                                form.setData((data) => ({
                                    ...data,
                                    amount: e.target.value,
                                    allocations: allocateOldestFirst(documents, toCents(e.target.value)),
                                }))
                            }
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
                    <Field label="Reference">
                        <Input
                            value={form.data.reference}
                            onChange={(e) => form.setData('reference', e.target.value)}
                        />
                    </Field>
                </FieldGrid>
                <div>
                    <h3 className="mb-2 text-sm font-medium">Bills this payment settles</h3>
                    <AllocationTable
                        documents={documents}
                        values={form.data.allocations}
                        onChange={(allocations) => form.setData('allocations', allocations)}
                        empty={
                            form.data.vendor_id
                                ? 'No approved bills to pay for this vendor in this unit.'
                                : 'Choose a vendor to see bills to pay.'
                        }
                    />
                </div>
            </div>
        </Modal>
    );
}
