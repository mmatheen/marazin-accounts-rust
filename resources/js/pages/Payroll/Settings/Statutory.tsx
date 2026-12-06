import { router } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import { Button, Field, Figure, FigureStrip, Input, Panel, Table, formatMoney } from '@/components/payroll/ui';
import SettingsTabs from '@/components/payroll/SettingsTabs';
import PayrollLayout from '@/layouts/PayrollLayout';
import type { ApitCheck, StatutoryRateSet } from '@/types/payroll';

interface Props {
    rate_sets: StatutoryRateSet[];
    check: ApitCheck | null;
    input: { period: string | null; taxable_pay: string | null; epf_base: string | null };
}

const percent = (rate: string) => `${Number((Number(rate) * 100).toFixed(2))}%`;

function thisMonth(): string {
    return new Date().toISOString().slice(0, 7);
}

export default function Statutory({ rate_sets, check, input }: Props) {
    const [period, setPeriod] = useState(input.period ?? thisMonth());
    const [taxablePay, setTaxablePay] = useState(input.taxable_pay ?? '');
    const [epfBase, setEpfBase] = useState(input.epf_base ?? '');

    const submit = (event: FormEvent) => {
        event.preventDefault();
        router.get(
            '/payroll/settings/statutory',
            { period, taxable_pay: taxablePay, ...(epfBase ? { epf_base: epfBase } : {}) },
            { preserveState: true, preserveScroll: true },
        );
    };

    return (
        <PayrollLayout
            title="Payroll settings"
            description="EPF, ETF and APIT rates by the month they take effect, and a checker for one month's deductions."
        >
            <SettingsTabs value="statutory" />
            <div className="grid gap-6">
                <Panel title="APIT checker">
                    <form onSubmit={submit} className="grid gap-3 sm:grid-cols-4">
                        <Field label="Month">
                            <Input type="month" value={period} onChange={(event) => setPeriod(event.target.value)} />
                        </Field>
                        <Field label="Monthly taxable pay" hint="Pay that APIT applies to">
                            <Input
                                inputMode="decimal"
                                value={taxablePay}
                                onChange={(event) => setTaxablePay(event.target.value)}
                                placeholder="250000"
                            />
                        </Field>
                        <Field label="EPF base" hint="Leave empty to use the taxable pay">
                            <Input
                                inputMode="decimal"
                                value={epfBase}
                                onChange={(event) => setEpfBase(event.target.value)}
                            />
                        </Field>
                        <div className="flex items-start pt-[22px]">
                            <Button type="submit" variant="primary" disabled={!taxablePay}>
                                Check
                            </Button>
                        </div>
                    </form>
                    {check && <Result check={check} />}
                </Panel>

                {rate_sets.map((set) => (
                    <Panel key={set.id} flush title={`${set.label} · from ${set.effective_from.slice(0, 7)}`}>
                        <div className="grid gap-4 p-4 sm:grid-cols-[1fr_2fr]">
                            <dl className="grid content-start gap-2 text-sm">
                                <Rate label="EPF, employee" value={percent(set.epf_employee)} />
                                <Rate label="EPF, employer" value={percent(set.epf_employer)} />
                                <Rate label="ETF, employer" value={percent(set.etf_employer)} />
                                <Rate
                                    label="Rounding"
                                    value={set.rounding === 'rupee' ? 'To the rupee' : 'To the cent'}
                                />
                            </dl>
                            <Table head={['Annual taxable pay', 'APIT rate']}>
                                {set.apit_bands.map((band, index) => {
                                    const from = index === 0 ? '0' : set.apit_bands[index - 1].up_to;
                                    return (
                                        <tr key={index}>
                                            <td>
                                                {band.up_to
                                                    ? `${formatMoney(from)} to ${formatMoney(band.up_to)}`
                                                    : `Over ${formatMoney(from)}`}
                                            </td>
                                            <td className="num">{percent(band.rate)}</td>
                                        </tr>
                                    );
                                })}
                            </Table>
                        </div>
                    </Panel>
                ))}
            </div>
        </PayrollLayout>
    );
}

function Rate({ label, value }: { label: string; value: string }) {
    return (
        <div className="flex justify-between gap-4 border-b border-rule pb-2">
            <dt className="text-muted">{label}</dt>
            <dd className="num font-medium">{value}</dd>
        </div>
    );
}

function Result({ check }: { check: ApitCheck }) {
    return (
        <div className="mt-5 grid gap-4">
            <FigureStrip>
                <Figure
                    label="APIT this month"
                    value={formatMoney(check.monthly_apit)}
                    sub={`${formatMoney(check.annual_tax)} a year`}
                />
                <Figure
                    label="EPF, employee"
                    value={formatMoney(check.epf_employee)}
                    sub={`on ${formatMoney(check.epf_base)}`}
                />
                <Figure label="EPF, employer" value={formatMoney(check.epf_employer)} />
                <Figure label="ETF, employer" value={formatMoney(check.etf)} />
            </FigureStrip>
            <div>
                <p className="mb-2 text-sm text-muted">
                    APIT is worked out on a year of this pay ({formatMoney(check.annual_taxable)}), then divided by 12.
                    Rates: {check.rates}.
                </p>
                <Table head={['Band of annual pay', 'Rate', 'Pay in band', 'Tax']}>
                    {check.bands.map((band, index) => (
                        <tr key={index} className={Number(band.taxed) === 0 ? 'text-faint' : ''}>
                            <td>
                                {band.to
                                    ? `${formatMoney(band.from)} to ${formatMoney(band.to)}`
                                    : `Over ${formatMoney(band.from)}`}
                            </td>
                            <td className="num">{percent(band.rate)}</td>
                            <td className="num">{formatMoney(band.taxed)}</td>
                            <td className="num">{formatMoney(band.tax)}</td>
                        </tr>
                    ))}
                </Table>
            </div>
        </div>
    );
}
