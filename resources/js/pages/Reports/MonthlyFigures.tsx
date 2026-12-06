import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Card, Cell, Field, Table, buttonClass, formatMoney, formatMonth, inputClass } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import { metricLabel, metrics } from '@/types/management';
import type { PeriodActual } from '@/types/management';
import type { Unit } from '@/types/payroll';

interface Props {
    actuals: PeriodActual[];
    units: Unit[];
}

function lastMonth(): string {
    const now = new Date();
    return new Date(Date.UTC(now.getFullYear(), now.getMonth() - 1, 1)).toISOString().slice(0, 7);
}

export default function MonthlyFigures({ actuals, units }: Props) {
    const form = useForm({
        business_unit_id: String(units[0]?.id ?? ''),
        month: lastMonth(),
        figures: {} as Record<string, string>,
    });
    const errors = form.errors as Record<string, string | undefined>;
    const unitCode = (id: number) => units.find((u) => u.id === id)?.code ?? `#${id}`;
    const isMoney = (metric: PeriodActual['metric']) => metrics.find((m) => m.value === metric)?.money ?? true;

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            business_unit_id: Number(data.business_unit_id),
            scope_type: 'unit',
            scope_id: Number(data.business_unit_id),
            period: `${data.month}-01`,
            figures: Object.entries(data.figures)
                .filter(([, amount]) => amount.trim() !== '')
                .map(([metric, amount]) => ({ metric, amount: amount.trim() })),
        }));
        form.put('/accounting/monthly-figures', { onSuccess: () => form.setData('figures', {}) });
    }

    return (
        <AppLayout title="Monthly figures" pageErrorKeys={['figures']}>
            <p className="text-sm text-muted">
                A unit's figures for a month. Investor statements, budget vs actual and the dashboard use them where the
                ledger and Academy don't supply them yet.
            </p>

            <Card title="Enter a month">
                <form onSubmit={submit} className="space-y-3">
                    <div className="grid gap-3 md:grid-cols-4">
                        <Field label="Unit" error={errors.business_unit_id}>
                            <select
                                value={form.data.business_unit_id}
                                onChange={(e) => form.setData('business_unit_id', e.target.value)}
                                className={inputClass}
                            >
                                {units.map((unit) => (
                                    <option key={unit.id} value={unit.id}>
                                        {unit.code} · {unit.name}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <Field label="Month" error={errors.period}>
                            <input
                                type="month"
                                value={form.data.month}
                                onChange={(e) => form.setData('month', e.target.value)}
                                className={inputClass}
                            />
                        </Field>
                    </div>
                    <div className="grid gap-3 md:grid-cols-4">
                        {metrics.map((metric) => (
                            <Field key={metric.value} label={metric.label}>
                                <input
                                    inputMode="decimal"
                                    value={form.data.figures[metric.value] ?? ''}
                                    onChange={(e) =>
                                        form.setData('figures', {
                                            ...form.data.figures,
                                            [metric.value]: e.target.value,
                                        })
                                    }
                                    className={`${inputClass} text-right`}
                                />
                            </Field>
                        ))}
                    </div>
                    <p className="text-xs text-faint">Only the boxes you fill in are saved; others keep their value.</p>
                    <button type="submit" disabled={form.processing} className={buttonClass}>
                        Save figures
                    </button>
                </form>
            </Card>

            <Card title="Figures entered">
                <Table head={['Month', 'Unit', 'Measure', 'Amount', 'Source']} empty="No figures yet.">
                    {actuals.map((actual) => (
                        <tr key={actual.id}>
                            <Cell>{formatMonth(actual.period)}</Cell>
                            <Cell>{unitCode(actual.business_unit_id)}</Cell>
                            <Cell>{metricLabel(actual.metric)}</Cell>
                            <Cell right>
                                {isMoney(actual.metric)
                                    ? formatMoney(actual.amount)
                                    : Number(actual.amount).toLocaleString('en-GB')}
                            </Cell>
                            <Cell>{actual.source}</Cell>
                        </tr>
                    ))}
                </Table>
            </Card>
        </AppLayout>
    );
}
