import { Form, Link } from '@inertiajs/react';

import { Card, Cell, Field, Table, buttonClass, formatMoney, humanize, inputClass } from '@/components/ui';
import { UnitSelect } from '@/components/payroll/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Agreement, Investor } from '@/types/management';
import type { Unit } from '@/types/payroll';

interface Props {
    investor: Investor;
    agreements: Agreement[];
    units: Unit[];
}

export default function InvestorShow({ investor, agreements, units }: Props) {
    return (
        <AppLayout title={investor.name}>
            <Link href="/investors" className="text-sm text-muted underline">
                Back to investors
            </Link>
            <p className="text-sm text-muted">
                {[investor.email, investor.phone].filter(Boolean).join(' · ') || 'No contact details.'}
            </p>

            <Card title="Agreements">
                <Table
                    head={['Reference', 'Scope', 'Invested', 'Share', 'Basis', 'Minimum', 'From', 'To']}
                    empty="No agreements yet."
                >
                    {agreements.map((agreement) => (
                        <tr key={agreement.id}>
                            <Cell>
                                <Link href={`/investor-agreements/${agreement.id}`} className="underline">
                                    {agreement.reference}
                                </Link>
                            </Cell>
                            <Cell>
                                {humanize(agreement.scope_type)}: {agreement.scope_name}
                            </Cell>
                            <Cell right>{formatMoney(agreement.amount)}</Cell>
                            <Cell right>{Number(agreement.profit_share_percent)}%</Cell>
                            <Cell>{humanize(agreement.profit_basis)}</Cell>
                            <Cell>
                                {agreement.minimum_payout === 'none'
                                    ? 'None'
                                    : `${humanize(agreement.minimum_payout)} ${formatMoney(agreement.minimum_payout_amount)}`}
                            </Cell>
                            <Cell>{agreement.starts_on}</Cell>
                            <Cell>{agreement.ends_on ?? 'Open'}</Cell>
                        </tr>
                    ))}
                </Table>
            </Card>

            <Card title="New agreement">
                <Form
                    action={`/investors/${investor.id}/agreements`}
                    method="post"
                    resetOnSuccess
                    className="grid gap-3 md:grid-cols-4"
                    transform={(data) => ({ ...data, scope_id: data.scope_id || data.business_unit_id })}
                >
                    {({ errors, processing }) => (
                        <>
                            <Field label="Reference" error={errors.reference}>
                                <input name="reference" className={inputClass} />
                            </Field>
                            <Field label="Unit" error={errors.business_unit_id}>
                                <UnitSelect units={units} />
                            </Field>
                            <Field label="Profit from" error={errors.scope_type}>
                                <select name="scope_type" className={inputClass} defaultValue="unit">
                                    <option value="unit">The whole unit</option>
                                    <option value="course">A course</option>
                                    <option value="batch">A batch</option>
                                    <option value="project">A project</option>
                                    <option value="product">A product</option>
                                </select>
                            </Field>
                            <Field label="Scope name" error={errors.scope_name}>
                                <input name="scope_name" placeholder="e.g. Marazin Academy" className={inputClass} />
                            </Field>
                            <Field label="Course, batch or project id (blank for the unit)" error={errors.scope_id}>
                                <input name="scope_id" inputMode="numeric" className={inputClass} />
                            </Field>
                            <Field label="Amount invested" error={errors.amount}>
                                <input name="amount" inputMode="decimal" className={inputClass} />
                            </Field>
                            <Field label="Profit share %" error={errors.profit_share_percent}>
                                <input name="profit_share_percent" inputMode="decimal" className={inputClass} />
                            </Field>
                            <Field label="Profit basis" error={errors.profit_basis}>
                                <select name="profit_basis" className={inputClass} defaultValue="accrual">
                                    <option value="accrual">Accrual</option>
                                    <option value="cash">Cash</option>
                                </select>
                            </Field>
                            <Field label="Starts on" error={errors.starts_on}>
                                <input name="starts_on" type="date" className={inputClass} />
                            </Field>
                            <Field label="Ends on (optional)" error={errors.ends_on}>
                                <input name="ends_on" type="date" className={inputClass} />
                            </Field>
                            <Field label="Payouts" error={errors.payout_frequency}>
                                <select name="payout_frequency" className={inputClass} defaultValue="monthly">
                                    <option value="monthly">Monthly</option>
                                    <option value="quarterly">Quarterly</option>
                                    <option value="half_yearly">Half-yearly</option>
                                    <option value="yearly">Yearly</option>
                                </select>
                            </Field>
                            <Field label="Losses" error={errors.carries_losses_forward}>
                                <select name="carries_losses_forward" className={inputClass} defaultValue="true">
                                    <option value="true">Carried forward against later profit</option>
                                    <option value="false">Not carried forward</option>
                                </select>
                            </Field>
                            <Field label="Minimum payout" error={errors.minimum_payout}>
                                <select name="minimum_payout" className={inputClass} defaultValue="none">
                                    <option value="none">None</option>
                                    <option value="advance">Advance (recovered later)</option>
                                    <option value="guaranteed">Guaranteed</option>
                                </select>
                            </Field>
                            <Field label="Minimum amount a month" error={errors.minimum_payout_amount}>
                                <input
                                    name="minimum_payout_amount"
                                    inputMode="decimal"
                                    defaultValue="0"
                                    className={inputClass}
                                />
                            </Field>
                            <div className="flex items-end">
                                <button type="submit" disabled={processing} className={buttonClass}>
                                    Save agreement
                                </button>
                            </div>
                        </>
                    )}
                </Form>
            </Card>
        </AppLayout>
    );
}
