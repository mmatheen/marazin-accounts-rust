import { Link, router, useForm } from '@inertiajs/react';
import { useState } from 'react';

import {
    Cents,
    FieldGrid,
    FormErrors,
    MoneySelect,
    accountLabel,
    toCents,
    toId,
    toRupees,
} from '@/components/accounting/kit';
import SalesLines, { salesLinesPayload, type SalesLine } from '@/components/accounting/SalesLines';
import { invoiceTypes } from '@/components/accounting/salesTabs';
import {
    Button,
    Figure,
    FigureStrip,
    Field,
    Input,
    Modal,
    PageHeader,
    Panel,
    StatusBadge,
    Table,
    Tabs,
    Textarea,
} from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type {
    Abilities,
    AccountOption,
    ClientPaymentAllocation,
    ClientRefund,
    CreditNote,
    Invoice,
    MoneyOption,
    Place,
} from '@/types/accounting';

interface Props {
    invoice: Invoice;
    allocations: ClientPaymentAllocation[];
    credit_notes: CreditNote[];
    refunds: ClientRefund[];
    accounts: AccountOption[];
    money: MoneyOption[];
    locations: Place[];
    today: string;
    can: Abilities;
}

export default function InvoiceShow({
    invoice,
    allocations,
    credit_notes,
    refunds,
    accounts,
    money,
    today,
    can,
}: Props) {
    const [tab, setTab] = useState<'lines' | 'payments'>('lines');
    const [dialog, setDialog] = useState<'credit' | 'refund' | 'void' | null>(null);
    const balance = invoice.total_cents - invoice.paid_cents - invoice.credited_cents + invoice.refunded_cents;
    const isDraft = invoice.status === 'draft';
    const isOpen = invoice.status === 'issued' || invoice.status === 'partially_paid';
    const unit = String(invoice.business_unit_id);

    return (
        <AppLayout>
            <PageHeader
                back={{ href: '/sales/invoices', label: 'Invoices' }}
                title={
                    <span className="flex items-center gap-3">
                        {invoice.number ?? 'Draft invoice'} <StatusBadge value={invoice.status} />
                    </span>
                }
                description={`${invoice.client?.name ?? ''} · ${
                    invoiceTypes.find((type) => type.value === invoice.invoice_type)?.label ?? ''
                } · issued ${invoice.issued_on}, due ${invoice.due_on}`}
                actions={
                    can.create && (
                        <>
                            {isDraft && (
                                <Button
                                    variant="primary"
                                    onClick={() => router.post(`/sales/invoices/${invoice.id}/issue`)}
                                >
                                    Issue invoice
                                </Button>
                            )}
                            {isOpen && (
                                <Link
                                    href="/sales/payments"
                                    className="inline-flex h-9 items-center rounded-md bg-[var(--unit)] px-3.5 text-sm font-medium text-white hover:brightness-110"
                                >
                                    Record payment
                                </Link>
                            )}
                            {isOpen && <Button onClick={() => setDialog('credit')}>Credit note</Button>}
                            {invoice.paid_cents > 0 && <Button onClick={() => setDialog('refund')}>Refund</Button>}
                            {isOpen && invoice.paid_cents === 0 && (
                                <Button variant="danger" onClick={() => setDialog('void')}>
                                    Void
                                </Button>
                            )}
                        </>
                    )
                }
            />

            <FigureStrip>
                <Figure
                    label="Total"
                    value={<Cents value={invoice.total_cents} />}
                    sub={`Tax ${(invoice.tax_cents / 100).toFixed(2)}`}
                />
                <Figure label="Paid" value={<Cents value={invoice.paid_cents} />} />
                <Figure label="Credited" value={<Cents value={invoice.credited_cents} />} />
                <Figure
                    label="Balance due"
                    value={<Cents value={isDraft || invoice.status === 'void' ? 0 : balance} />}
                />
            </FigureStrip>

            <Tabs
                value={tab}
                onChange={setTab}
                items={[
                    { value: 'lines', label: 'Lines' },
                    { value: 'payments', label: 'Payments, credits and refunds' },
                ]}
            />

            {tab === 'lines' &&
                (isDraft && can.create ? (
                    <EditLines invoice={invoice} accounts={accounts} unit={unit} />
                ) : (
                    <Panel flush>
                        <Table>
                            <thead>
                                <tr>
                                    <th>Description</th>
                                    <th>Income account</th>
                                    <th className="num">Qty</th>
                                    <th className="num">Unit price</th>
                                    <th className="num">Amount</th>
                                </tr>
                            </thead>
                            <tbody>
                                {(invoice.lines ?? []).map((line) => (
                                    <tr key={line.id}>
                                        <td>{line.description}</td>
                                        <td>
                                            {line.account_id
                                                ? accountLabel(accounts, line.account_id)
                                                : 'By invoice type'}
                                        </td>
                                        <td className="num">{Number(line.quantity)}</td>
                                        <td className="num">
                                            <Cents value={line.unit_price_cents} />
                                        </td>
                                        <td className="num">
                                            <Cents value={line.amount_cents} />
                                        </td>
                                    </tr>
                                ))}
                                {invoice.discount_cents > 0 && (
                                    <tr>
                                        <td colSpan={4}>Discount</td>
                                        <td className="num">
                                            −<Cents value={invoice.discount_cents} />
                                        </td>
                                    </tr>
                                )}
                                {invoice.tax_cents > 0 && (
                                    <tr>
                                        <td colSpan={4}>Tax</td>
                                        <td className="num">
                                            <Cents value={invoice.tax_cents} />
                                        </td>
                                    </tr>
                                )}
                            </tbody>
                        </Table>
                        {invoice.notes && (
                            <p className="border-t border-rule px-4 py-3 text-sm text-muted">{invoice.notes}</p>
                        )}
                    </Panel>
                ))}

            {tab === 'payments' && (
                <div className="space-y-6">
                    <Panel title="Payments received" flush>
                        <Table head={['Receipt', 'Amount']} empty="No payments against this invoice yet.">
                            {allocations.map((allocation) => (
                                <tr key={allocation.id}>
                                    <td>Receipt #{allocation.client_payment_id}</td>
                                    <td className="num">
                                        <Cents value={allocation.amount_cents} />
                                    </td>
                                </tr>
                            ))}
                        </Table>
                    </Panel>
                    <Panel title="Credit notes" flush>
                        <Table head={['Number', 'Date', 'Reason', 'Amount']} empty="No credit notes.">
                            {credit_notes.map((note) => (
                                <tr key={note.id}>
                                    <td>{note.number}</td>
                                    <td>{note.issued_on}</td>
                                    <td>{note.reason}</td>
                                    <td className="num">
                                        <Cents value={note.amount_cents} />
                                    </td>
                                </tr>
                            ))}
                        </Table>
                    </Panel>
                    <Panel title="Refunds" flush>
                        <Table head={['Date', 'Paid from', 'Reason', 'Status', 'Amount']} empty="No refunds.">
                            {refunds.map((refund) => (
                                <tr key={refund.id}>
                                    <td>{refund.paid_on}</td>
                                    <td>{accountLabel(accounts, refund.account_id)}</td>
                                    <td>{refund.reason}</td>
                                    <td>
                                        <StatusBadge value={refund.status} />
                                    </td>
                                    <td className="num">
                                        <Cents value={refund.amount_cents} />
                                    </td>
                                </tr>
                            ))}
                        </Table>
                    </Panel>
                </div>
            )}

            <CreditNoteDialog
                open={dialog === 'credit'}
                onClose={() => setDialog(null)}
                invoice={invoice}
                today={today}
                balance={balance}
            />
            <RefundDialog
                open={dialog === 'refund'}
                onClose={() => setDialog(null)}
                invoice={invoice}
                today={today}
                money={money}
                unit={unit}
            />
            <VoidDialog open={dialog === 'void'} onClose={() => setDialog(null)} invoice={invoice} today={today} />
        </AppLayout>
    );
}

function EditLines({ invoice, accounts, unit }: { invoice: Invoice; accounts: AccountOption[]; unit: string }) {
    const form = useForm({
        discount: toRupees(invoice.discount_cents),
        lines: (invoice.lines ?? []).map((line): SalesLine => ({
            description: line.description,
            quantity: String(Number(line.quantity)),
            unit_price: toRupees(line.unit_price_cents),
            account_id: line.account_id ? String(line.account_id) : '',
        })),
    });
    const save = () => {
        form.transform((data) => ({ discount_cents: toCents(data.discount), lines: salesLinesPayload(data.lines) }));
        form.patch(`/sales/invoices/${invoice.id}`, { preserveScroll: true });
    };
    return (
        <Panel
            title="Lines"
            actions={
                <Button size="sm" disabled={form.processing || !form.isDirty} onClick={save}>
                    Save lines
                </Button>
            }
        >
            <div className="space-y-4">
                <FormErrors errors={form.errors as Record<string, string | undefined>} />
                <SalesLines
                    lines={form.data.lines}
                    onChange={(lines) => form.setData('lines', lines)}
                    accounts={accounts}
                    unit={unit}
                />
                <Field label="Discount" className="max-w-xs">
                    <Input
                        inputMode="decimal"
                        value={form.data.discount}
                        onChange={(e) => form.setData('discount', e.target.value)}
                    />
                </Field>
            </div>
        </Panel>
    );
}

function CreditNoteDialog({
    open,
    onClose,
    invoice,
    today,
    balance,
}: {
    open: boolean;
    onClose: () => void;
    invoice: Invoice;
    today: string;
    balance: number;
}) {
    const form = useForm({ amount: toRupees(balance), issued_on: today, reason: '' });
    const errors = form.errors as Record<string, string | undefined>;
    const submit = () => {
        form.transform((data) => ({ ...data, amount_cents: toCents(data.amount) }));
        form.post(`/sales/invoices/${invoice.id}/credit-notes`, { onSuccess: onClose });
    };
    return (
        <Modal
            open={open}
            onClose={onClose}
            title="Issue a credit note"
            footer={
                <>
                    <Button onClick={onClose}>Cancel</Button>
                    <Button variant="primary" disabled={form.processing} onClick={submit}>
                        Issue credit note
                    </Button>
                </>
            }
        >
            <div className="space-y-4">
                <p className="text-sm text-muted">
                    Reduces what the client owes on this invoice and reverses the income.
                </p>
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

function RefundDialog({
    open,
    onClose,
    invoice,
    today,
    money,
    unit,
}: {
    open: boolean;
    onClose: () => void;
    invoice: Invoice;
    today: string;
    money: MoneyOption[];
    unit: string;
}) {
    const form = useForm({ account_id: '', amount: '', paid_on: today, reason: '' });
    const errors = form.errors as Record<string, string | undefined>;
    const submit = () => {
        form.transform((data) => ({
            account_id: toId(data.account_id),
            amount_cents: toCents(data.amount),
            paid_on: data.paid_on,
            reason: data.reason,
        }));
        form.post(`/sales/invoices/${invoice.id}/refunds`, { onSuccess: onClose });
    };
    return (
        <Modal
            open={open}
            onClose={onClose}
            title="Refund the client"
            footer={
                <>
                    <Button onClick={onClose}>Cancel</Button>
                    <Button variant="primary" disabled={form.processing} onClick={submit}>
                        Refund
                    </Button>
                </>
            }
        >
            <div className="space-y-4">
                <p className="text-sm text-muted">
                    Refunds over the approval limit wait for approval before they are paid.
                </p>
                <FieldGrid>
                    <Field label="Paid from" error={errors.account_id}>
                        <MoneySelect
                            money={money}
                            unit={unit}
                            value={form.data.account_id}
                            onChange={(value) => form.setData('account_id', value)}
                        />
                    </Field>
                    <Field label="Amount" error={errors.amount_cents}>
                        <Input
                            inputMode="decimal"
                            value={form.data.amount}
                            onChange={(e) => form.setData('amount', e.target.value)}
                        />
                    </Field>
                    <Field label="Date" error={errors.paid_on}>
                        <Input
                            type="date"
                            value={form.data.paid_on}
                            onChange={(e) => form.setData('paid_on', e.target.value)}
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

function VoidDialog({
    open,
    onClose,
    invoice,
    today,
}: {
    open: boolean;
    onClose: () => void;
    invoice: Invoice;
    today: string;
}) {
    const form = useForm({ voided_on: today });
    return (
        <Modal
            open={open}
            onClose={onClose}
            title="Void this invoice"
            footer={
                <>
                    <Button onClick={onClose}>Keep it</Button>
                    <Button
                        variant="danger"
                        disabled={form.processing}
                        onClick={() => form.post(`/sales/invoices/${invoice.id}/void`, { onSuccess: onClose })}
                    >
                        Void invoice
                    </Button>
                </>
            }
        >
            <div className="space-y-4">
                <p className="text-sm text-muted">
                    Posts a reversing entry on the date below. The invoice number stays used.
                </p>
                <Field label="Void date" error={form.errors.voided_on}>
                    <Input
                        type="date"
                        value={form.data.voided_on}
                        onChange={(e) => form.setData('voided_on', e.target.value)}
                    />
                </Field>
            </div>
        </Modal>
    );
}
