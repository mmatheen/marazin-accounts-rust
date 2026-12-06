import { Form, Link } from '@inertiajs/react';

import { Card, Cell, Field, Table, buttonClass, formatMoney, formatMonth, humanize, inputClass } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { AgreementDetail, Investor } from '@/types/management';
import type { Unit } from '@/types/payroll';

interface Props {
    investor: Investor;
    detail: AgreementDetail;
    units: Unit[];
}

function Term({ label, value }: { label: string; value: string }) {
    return (
        <div>
            <dt className="text-xs uppercase text-faint">{label}</dt>
            <dd className="text-sm text-ink">{value}</dd>
        </div>
    );
}

export default function AgreementShow({ investor, detail, units }: Props) {
    const unit = units.find((u) => u.id === detail.business_unit_id);
    const today = new Date().toISOString().slice(0, 10);

    return (
        <AppLayout title={`${detail.reference} · ${investor.name}`}>
            <Link href={`/investors/${investor.id}`} className="text-sm text-muted underline">
                Back to {investor.name}
            </Link>

            <Card title="Terms">
                <dl className="grid gap-4 sm:grid-cols-3 lg:grid-cols-6">
                    <Term label="Unit" value={unit ? `${unit.code} · ${unit.name}` : '—'} />
                    <Term label="Profit from" value={`${humanize(detail.scope_type)}: ${detail.scope_name}`} />
                    <Term label="Invested" value={formatMoney(detail.amount)} />
                    <Term
                        label="Share"
                        value={`${Number(detail.profit_share_percent)}% of ${detail.profit_basis} profit`}
                    />
                    <Term
                        label="Minimum"
                        value={
                            detail.minimum_payout === 'none'
                                ? 'None'
                                : `${humanize(detail.minimum_payout)} ${formatMoney(detail.minimum_payout_amount)}`
                        }
                    />
                    <Term label="Payable now" value={formatMoney(detail.payable_balance)} />
                </dl>
            </Card>

            <Card title="Monthly statements">
                <Form
                    action={`/investor-agreements/${detail.id}/statements`}
                    method="post"
                    className="mb-4 flex flex-wrap items-end gap-3"
                    transform={(data) => ({ period: data.period ? `${data.period}-01` : '' })}
                >
                    {({ errors, processing }) => (
                        <>
                            <Field label="Month" error={errors.period}>
                                <input name="period" type="month" className={inputClass} />
                            </Field>
                            <button type="submit" disabled={processing} className={buttonClass}>
                                Work out statement
                            </button>
                        </>
                    )}
                </Form>
                <Table
                    head={['Month', 'Profit', 'Loss b/f', 'Share', 'Advance recovered', 'Top-up', 'Payout due', '']}
                    empty="No statements yet. Enter the month's figures first, then work out the statement."
                >
                    {detail.statements.map((statement) => (
                        <tr key={statement.id}>
                            <Cell>{formatMonth(statement.period)}</Cell>
                            <Cell right>{formatMoney(statement.scope_profit)}</Cell>
                            <Cell right>{formatMoney(statement.loss_brought_forward)}</Cell>
                            <Cell right>{formatMoney(statement.share_amount)}</Cell>
                            <Cell right>{formatMoney(statement.advance_recovered)}</Cell>
                            <Cell right>{formatMoney(statement.minimum_top_up)}</Cell>
                            <Cell right>{formatMoney(statement.payout_due)}</Cell>
                            <Cell>
                                <span className="flex gap-2">
                                    <a
                                        href={`/investor-statements/${statement.id}/export?format=pdf`}
                                        className="underline"
                                    >
                                        PDF
                                    </a>
                                    <a
                                        href={`/investor-statements/${statement.id}/export?format=xlsx`}
                                        className="underline"
                                    >
                                        Excel
                                    </a>
                                </span>
                            </Cell>
                        </tr>
                    ))}
                </Table>
            </Card>

            <Card title="Payouts">
                <Form
                    action={`/investor-agreements/${detail.id}/payouts`}
                    method="post"
                    resetOnSuccess
                    className="mb-4 grid gap-3 md:grid-cols-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field label="Paid on" error={errors.paid_on}>
                                <input name="paid_on" type="date" defaultValue={today} className={inputClass} />
                            </Field>
                            <Field label="Amount" error={errors.amount}>
                                <input name="amount" inputMode="decimal" className={inputClass} />
                            </Field>
                            <Field label="Reference" error={errors.reference}>
                                <input name="reference" className={inputClass} />
                            </Field>
                            <div className="flex items-end">
                                <button type="submit" disabled={processing} className={buttonClass}>
                                    Record payout
                                </button>
                            </div>
                        </>
                    )}
                </Form>
                <Table head={['Paid on', 'Amount', 'Reference']} empty="No payouts yet.">
                    {detail.payouts.map((payout) => (
                        <tr key={payout.id}>
                            <Cell>{payout.paid_on}</Cell>
                            <Cell right>{formatMoney(payout.amount)}</Cell>
                            <Cell>{payout.reference ?? '—'}</Cell>
                        </tr>
                    ))}
                </Table>
            </Card>
        </AppLayout>
    );
}
