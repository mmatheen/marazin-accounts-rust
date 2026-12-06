import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Card, Cell, Field, Table, buttonClass, formatMonth, humanize, inputClass } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import { metricLabel } from '@/types/management';
import type { Budget, Metric } from '@/types/management';
import type { Unit } from '@/types/payroll';

interface Props {
    budgets: Budget[];
    units: Unit[];
}

const gridMetrics: Metric[] = ['revenue', 'expenses', 'collections', 'leads', 'first_payments'];

function monthsFrom(start: string): string[] {
    if (!start) return [];
    const [year, month] = start.split('-').map(Number);
    return Array.from({ length: 12 }, (_, i) => {
        const date = new Date(Date.UTC(year, month - 1 + i, 1));
        return date.toISOString().slice(0, 10);
    });
}

function fiscalYearStart(): string {
    const now = new Date();
    const year = now.getMonth() >= 3 ? now.getFullYear() : now.getFullYear() - 1;
    return `${year}-04-01`;
}

export default function BudgetsIndex({ budgets, units }: Props) {
    const form = useForm({
        name: '',
        business_unit_id: String(units[0]?.id ?? ''),
        scope_type: 'unit',
        scope_id: '',
        scope_name: '',
        starts_on: fiscalYearStart(),
        grid: {} as Record<string, string>,
    });
    const months = monthsFrom(form.data.starts_on);
    const unitName = (id: number) => units.find((u) => u.id === id);
    const errors = form.errors as Record<string, string | undefined>;

    function submit(event: FormEvent) {
        event.preventDefault();
        const unit = units.find((u) => String(u.id) === form.data.business_unit_id);
        form.transform((data) => ({
            name: data.name,
            business_unit_id: Number(data.business_unit_id),
            scope_type: data.scope_type,
            scope_id: data.scope_type === 'unit' ? Number(data.business_unit_id) : Number(data.scope_id),
            scope_name: data.scope_name || unit?.name || '',
            starts_on: data.starts_on,
            lines: Object.entries(data.grid)
                .filter(([, amount]) => amount.trim() !== '')
                .map(([key, amount]) => {
                    const [period, metric] = key.split('|');
                    return { period, metric, amount: amount.trim() };
                }),
        }));
        form.post('/accounting/budgets');
    }

    return (
        <AppLayout title="Budgets">
            <p className="text-sm text-muted">
                Monthly targets per unit, course or project. Open a budget to compare it with what actually happened.
            </p>

            <Card title={`${budgets.length} budgets`}>
                <Table head={['Budget', 'Unit', 'For', 'Starts']} empty="No budgets yet.">
                    {budgets.map((budget) => {
                        const unit = unitName(budget.business_unit_id);
                        return (
                            <tr key={budget.id}>
                                <Cell>
                                    <Link href={`/accounting/budgets/${budget.id}`} className="font-medium underline">
                                        {budget.name}
                                    </Link>
                                </Cell>
                                <Cell>{unit ? `${unit.code} · ${unit.name}` : '—'}</Cell>
                                <Cell>
                                    {humanize(budget.scope_type)}: {budget.scope_name}
                                </Cell>
                                <Cell>{formatMonth(budget.starts_on)}</Cell>
                            </tr>
                        );
                    })}
                </Table>
            </Card>

            <Card title="New budget">
                <form onSubmit={submit} className="space-y-4">
                    <div className="grid gap-3 md:grid-cols-5">
                        <Field label="Name" error={errors.name}>
                            <input
                                value={form.data.name}
                                onChange={(e) => form.setData('name', e.target.value)}
                                placeholder="e.g. Academy 2027/28"
                                className={inputClass}
                            />
                        </Field>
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
                        <Field label="For" error={errors.scope_type}>
                            <select
                                value={form.data.scope_type}
                                onChange={(e) => form.setData('scope_type', e.target.value)}
                                className={inputClass}
                            >
                                <option value="unit">The whole unit</option>
                                <option value="course">A course</option>
                                <option value="batch">A batch</option>
                                <option value="project">A project</option>
                            </select>
                        </Field>
                        {form.data.scope_type !== 'unit' && (
                            <>
                                <Field label="Its id" error={errors.scope_id}>
                                    <input
                                        value={form.data.scope_id}
                                        onChange={(e) => form.setData('scope_id', e.target.value)}
                                        inputMode="numeric"
                                        className={inputClass}
                                    />
                                </Field>
                                <Field label="Its name" error={errors.scope_name}>
                                    <input
                                        value={form.data.scope_name}
                                        onChange={(e) => form.setData('scope_name', e.target.value)}
                                        className={inputClass}
                                    />
                                </Field>
                            </>
                        )}
                        <Field label="First month" error={errors.starts_on}>
                            <input
                                type="date"
                                value={form.data.starts_on}
                                onChange={(e) => form.setData('starts_on', e.target.value)}
                                className={inputClass}
                            />
                        </Field>
                    </div>

                    <div className="overflow-x-auto">
                        <table className="text-sm">
                            <thead>
                                <tr className="text-left text-xs text-muted">
                                    <th className="px-2 py-1 font-medium">Month</th>
                                    {gridMetrics.map((metric) => (
                                        <th key={metric} className="px-2 py-1 font-medium">
                                            {metricLabel(metric)}
                                        </th>
                                    ))}
                                </tr>
                            </thead>
                            <tbody>
                                {months.map((month) => (
                                    <tr key={month}>
                                        <td className="whitespace-nowrap px-2 py-1">{formatMonth(month)}</td>
                                        {gridMetrics.map((metric) => {
                                            const key = `${month}|${metric}`;
                                            return (
                                                <td key={metric} className="px-1 py-1">
                                                    <input
                                                        aria-label={`${metricLabel(metric)} ${formatMonth(month)}`}
                                                        inputMode="decimal"
                                                        value={form.data.grid[key] ?? ''}
                                                        onChange={(e) =>
                                                            form.setData('grid', {
                                                                ...form.data.grid,
                                                                [key]: e.target.value,
                                                            })
                                                        }
                                                        className={`${inputClass} w-32 text-right`}
                                                    />
                                                </td>
                                            );
                                        })}
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                    {errors.lines && <p className="text-sm text-bad">{errors.lines}</p>}
                    <p className="text-xs text-faint">Leave a cell empty when there is no target for it.</p>

                    <button type="submit" disabled={form.processing} className={buttonClass}>
                        Save budget
                    </button>
                </form>
            </Card>
        </AppLayout>
    );
}
