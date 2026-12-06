import { Form, Link, router, useForm } from '@inertiajs/react';
import { useState } from 'react';

import { Cents, FieldGrid, accountLabel, nameOf, toCents, toRupees } from '@/components/accounting/kit';
import {
    Alert,
    Button,
    Field,
    Figure,
    FigureStrip,
    Input,
    Modal,
    PageHeader,
    Panel,
    StatusBadge,
    Table,
    Textarea,
    buttonClasses,
} from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type {
    Abilities,
    AccountOption,
    Bill,
    CostCentreOption,
    Unit,
    VendorCredit,
    VendorPaymentAllocation,
} from '@/types/accounting';

interface Props {
    bill: Bill;
    allocations: VendorPaymentAllocation[];
    credits: VendorCredit[];
    units: Unit[];
    accounts: AccountOption[];
    cost_centres: CostCentreOption[];
    today: string;
    can: Abilities;
}

export default function BillShow({ bill, allocations, credits, units, accounts, cost_centres, today, can }: Props) {
    const [crediting, setCrediting] = useState(false);
    const isExpense = bill.kind === 'expense';
    const outstanding = bill.total_cents - bill.paid_cents - bill.credited_cents;
    const isOpen = bill.status === 'open' || bill.status === 'partially_paid';
    const canSubmit = bill.status === 'draft' || bill.status === 'rejected';
    const back = isExpense
        ? { href: '/purchases/expenses', label: 'Expenses' }
        : { href: '/purchases/bills', label: 'Bills' };

    return (
        <AppLayout pageErrorKeys={['bill', 'attachment']}>
            <PageHeader
                back={back}
                title={
                    <span className="flex items-center gap-3">
                        {bill.number ?? (isExpense ? 'Draft expense' : 'Draft bill')}{' '}
                        <StatusBadge value={bill.status} />
                    </span>
                }
                description={[
                    bill.vendor?.name,
                    bill.vendor_reference,
                    `dated ${bill.bill_date}`,
                    isExpense ? null : `due ${bill.due_on}`,
                ]
                    .filter(Boolean)
                    .join(' · ')}
                actions={
                    can.create && (
                        <>
                            {canSubmit && (
                                <Button
                                    variant="primary"
                                    disabled={!bill.attachment_path}
                                    onClick={() => router.post(`/purchases/bills/${bill.id}/submission`)}
                                >
                                    Send for approval
                                </Button>
                            )}
                            {isOpen && !isExpense && (
                                <Link href="/purchases/payments" className={buttonClasses('primary')}>
                                    Record payment
                                </Link>
                            )}
                            {isOpen && <Button onClick={() => setCrediting(true)}>Vendor credit</Button>}
                        </>
                    )
                }
            />

            {canSubmit && !bill.attachment_path && (
                <div className="mb-6">
                    <Alert tone="warn">
                        Attach the {isExpense ? 'receipt' : 'bill'} before sending it for approval.
                    </Alert>
                </div>
            )}

            <FigureStrip>
                <Figure
                    label="Total"
                    value={<Cents value={bill.total_cents} />}
                    sub={
                        bill.currency !== 'LKR'
                            ? `${bill.currency} ${((bill.foreign_total_cents ?? 0) / 100).toFixed(2)} at ${bill.exchange_rate}`
                            : undefined
                    }
                />
                <Figure
                    label="Paid"
                    value={<Cents value={isExpense && bill.status === 'paid' ? bill.total_cents : bill.paid_cents} />}
                />
                <Figure label="Credited" value={<Cents value={bill.credited_cents} />} />
                <Figure label="Still to pay" value={<Cents value={isOpen ? outstanding : 0} />} />
            </FigureStrip>

            <div className="space-y-6">
                <Panel title="Lines" flush>
                    <Table head={['Description', 'Account', 'Cost centre', 'Unit', 'Amount']}>
                        {(bill.lines ?? []).map((line) => (
                            <tr key={line.id}>
                                <td>{line.description}</td>
                                <td>{accountLabel(accounts, line.account_id)}</td>
                                <td>{line.cost_centre_id ? nameOf(cost_centres, line.cost_centre_id) : '—'}</td>
                                <td>{nameOf(units, line.business_unit_id)}</td>
                                <td className="num">
                                    <Cents value={line.amount_cents} />
                                </td>
                            </tr>
                        ))}
                    </Table>
                    {bill.notes && <p className="border-t border-rule px-4 py-3 text-sm text-muted">{bill.notes}</p>}
                </Panel>

                <Panel title={isExpense ? 'Receipt' : 'Bill document'}>
                    {bill.attachment_path ? (
                        <p className="text-sm">Attached: {bill.attachment_path.split('/').pop()}</p>
                    ) : (
                        <p className="text-sm text-muted">Nothing attached yet.</p>
                    )}
                    {can.create && canSubmit && (
                        <Form
                            action={`/purchases/bills/${bill.id}/attachment`}
                            method="post"
                            className="mt-3 flex flex-wrap items-end gap-3"
                            options={{ preserveScroll: true }}
                        >
                            {({ processing, errors }) => (
                                <>
                                    <Field label="File" hint="PDF or photo." error={errors.attachment}>
                                        <input
                                            type="file"
                                            name="attachment"
                                            accept="application/pdf,image/*"
                                            className="text-sm"
                                        />
                                    </Field>
                                    <Button type="submit" disabled={processing}>
                                        {bill.attachment_path ? 'Replace' : 'Attach'}
                                    </Button>
                                </>
                            )}
                        </Form>
                    )}
                </Panel>

                {!isExpense && (
                    <Panel title="Payments and credits" flush>
                        <Table head={['Type', 'Reference', 'Date', 'Amount']} empty="Nothing paid or credited yet.">
                            {[
                                ...allocations.map((allocation) => (
                                    <tr key={`p${allocation.id}`}>
                                        <td>Payment</td>
                                        <td>#{allocation.vendor_payment_id}</td>
                                        <td>—</td>
                                        <td className="num">
                                            <Cents value={allocation.amount_cents} />
                                        </td>
                                    </tr>
                                )),
                                ...credits.map((credit) => (
                                    <tr key={`c${credit.id}`}>
                                        <td>Vendor credit</td>
                                        <td>
                                            {credit.number} · {credit.reason}
                                        </td>
                                        <td>{credit.issued_on}</td>
                                        <td className="num">
                                            <Cents value={credit.amount_cents} />
                                        </td>
                                    </tr>
                                )),
                            ]}
                        </Table>
                    </Panel>
                )}
            </div>

            <CreditDialog
                open={crediting}
                onClose={() => setCrediting(false)}
                bill={bill}
                today={today}
                outstanding={outstanding}
            />
        </AppLayout>
    );
}

function CreditDialog({
    open,
    onClose,
    bill,
    today,
    outstanding,
}: {
    open: boolean;
    onClose: () => void;
    bill: Bill;
    today: string;
    outstanding: number;
}) {
    const form = useForm({ amount: toRupees(outstanding), issued_on: today, reason: '' });
    const errors = form.errors as Record<string, string | undefined>;
    return (
        <Modal
            open={open}
            onClose={onClose}
            title="Record a vendor credit"
            footer={
                <>
                    <Button onClick={onClose}>Cancel</Button>
                    <Button
                        variant="primary"
                        disabled={form.processing}
                        onClick={() => {
                            form.transform((data) => ({
                                amount_cents: toCents(data.amount),
                                issued_on: data.issued_on,
                                reason: data.reason,
                            }));
                            form.post(`/purchases/bills/${bill.id}/vendor-credits`, { onSuccess: onClose });
                        }}
                    >
                        Record credit
                    </Button>
                </>
            }
        >
            <div className="space-y-4">
                <p className="text-sm text-muted">A credit note from the vendor reduces what is owed on this bill.</p>
                <FieldGrid>
                    <Field label="Amount" error={errors.amount_cents}>
                        <Input
                            inputMode="decimal"
                            value={form.data.amount}
                            onChange={(e) => form.setData('amount', e.target.value)}
                        />
                    </Field>
                    <Field label="Date" error={errors.issued_on}>
                        <Input
                            type="date"
                            value={form.data.issued_on}
                            onChange={(e) => form.setData('issued_on', e.target.value)}
                        />
                    </Field>
                </FieldGrid>
                <Field label="Reason" error={errors.reason}>
                    <Textarea value={form.data.reason} onChange={(e) => form.setData('reason', e.target.value)} />
                </Field>
            </div>
        </Modal>
    );
}
