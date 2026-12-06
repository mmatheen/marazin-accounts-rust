import { Form, Link, usePage } from '@inertiajs/react';

import BudgetVariance from '@/components/management/BudgetVariance';
import Tabs from '@/components/management/Tabs';
import { Card, Field, buttonClass, formatMoney, inputClass, secondaryButtonClass } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { AccountOption, Budget, Report, ReportCell, Variance } from '@/types/management';
import type { Unit } from '@/types/payroll';

type TabKey =
    | 'profit-and-loss'
    | 'balance-sheet'
    | 'trial-balance'
    | 'cash-flow'
    | 'receivables-aging'
    | 'payables-aging'
    | 'day-book'
    | 'budget-vs-actual'
    | 'general-ledger';

interface Props {
    tab: TabKey;
    report: Report | null;
    budgets: Budget[];
    budget: (Budget & { lines: Variance[] }) | null;
    units: Unit[];
    accounts: AccountOption[];
}

const tabs: { key: TabKey; label: string }[] = [
    { key: 'profit-and-loss', label: 'Profit and loss' },
    { key: 'balance-sheet', label: 'Balance sheet' },
    { key: 'trial-balance', label: 'Trial balance' },
    { key: 'cash-flow', label: 'Cash flow' },
    { key: 'receivables-aging', label: 'Receivables aging' },
    { key: 'payables-aging', label: 'Payables aging' },
    { key: 'day-book', label: 'Day book' },
    { key: 'budget-vs-actual', label: 'Budget vs actual' },
];

const filterKeys = ['business_unit_id', 'from', 'to', 'basis'];

function cellText(cell: ReportCell): string {
    switch (cell.kind) {
        case 'empty':
            return '';
        case 'text':
            return cell.value;
        case 'money':
            return formatMoney(cell.value);
        case 'count':
            return Number(cell.value).toLocaleString('en-GB');
        case 'percent':
            return `${Number(cell.value).toFixed(1)}%`;
    }
}

function ReportTable({ report }: { report: Report }) {
    return (
        <div className="overflow-x-auto">
            <table className="w-full text-sm">
                <thead className="border-b border-rule bg-sunken text-xs text-muted">
                    <tr>
                        {report.columns.map((column, i) => (
                            <th
                                key={i}
                                className={`px-3 py-2 font-medium ${column.numeric ? 'text-right' : 'text-left'}`}
                            >
                                {column.heading}
                            </th>
                        ))}
                    </tr>
                </thead>
                <tbody>
                    {report.rows.map((row, r) => (
                        <tr
                            key={r}
                            className={
                                row.style === 'section'
                                    ? 'bg-sunken font-semibold text-ink'
                                    : row.style === 'total'
                                      ? 'border-t border-rule-strong font-semibold text-ink'
                                      : 'border-t border-rule'
                            }
                        >
                            {row.cells.map((cell, c) => (
                                <td
                                    key={c}
                                    className={`px-3 py-1.5 ${
                                        report.columns[c]?.numeric ? 'text-right tabular-nums whitespace-nowrap' : ''
                                    }`}
                                >
                                    {cellText(cell)}
                                </td>
                            ))}
                        </tr>
                    ))}
                </tbody>
            </table>
            {report.rows.length === 0 && <p className="px-3 py-6 text-center text-sm text-muted">No entries.</p>}
        </div>
    );
}

export default function ReportsShow({ tab, report, budgets, budget, units, accounts }: Props) {
    const { url } = usePage();
    const query = new URLSearchParams(url.split('?')[1] ?? '');
    const kept = new URLSearchParams();
    filterKeys.forEach((key) => query.get(key) && kept.set(key, query.get(key)!));
    const keptQuery = kept.toString() ? `?${kept}` : '';
    const exportUrl = (format: string) => {
        const params = new URLSearchParams(query);
        params.set('format', format);
        return `/accounting/reports/${tab}/export?${params}`;
    };
    const isStatement = !['receivables-aging', 'payables-aging', 'budget-vs-actual'].includes(tab);

    return (
        <AppLayout title="Financial reports" pageErrorKeys={['account_id']}>
            <p className="text-sm text-muted">
                Statements from the ledger for one unit or the whole company, on accrual or cash basis.
            </p>

            <Tabs
                tabs={tabs.map((t) => ({ ...t, href: `/accounting/reports/${t.key}${keptQuery}` }))}
                current={tab === 'general-ledger' ? 'trial-balance' : tab}
            />

            {isStatement && (
                <Form
                    action={`/accounting/reports/${tab}`}
                    method="get"
                    className="flex flex-wrap items-end gap-3"
                    transform={(data) =>
                        Object.fromEntries(Object.entries(data).filter(([, value]) => value !== '' && value !== null))
                    }
                >
                    <Field label="Unit">
                        <select
                            name="business_unit_id"
                            defaultValue={query.get('business_unit_id') ?? ''}
                            className={inputClass}
                        >
                            <option value="">All units</option>
                            {units.map((unit) => (
                                <option key={unit.id} value={unit.id}>
                                    {unit.code} · {unit.name}
                                </option>
                            ))}
                        </select>
                    </Field>
                    {tab !== 'balance-sheet' && (
                        <Field label="From">
                            <input
                                name="from"
                                type="date"
                                defaultValue={query.get('from') ?? ''}
                                className={inputClass}
                            />
                        </Field>
                    )}
                    <Field label={tab === 'balance-sheet' ? 'As at' : 'To'}>
                        <input name="to" type="date" defaultValue={query.get('to') ?? ''} className={inputClass} />
                    </Field>
                    {tab !== 'cash-flow' && (
                        <Field label="Basis">
                            <select name="basis" defaultValue={query.get('basis') ?? 'accrual'} className={inputClass}>
                                <option value="accrual">Accrual</option>
                                <option value="cash">Cash</option>
                            </select>
                        </Field>
                    )}
                    {tab === 'general-ledger' && (
                        <Field label="Account">
                            <select
                                name="account_id"
                                defaultValue={query.get('account_id') ?? ''}
                                className={inputClass}
                            >
                                <option value="" disabled>
                                    Choose an account
                                </option>
                                {accounts.map((account) => (
                                    <option key={account.id} value={account.id}>
                                        {account.code} · {account.name}
                                    </option>
                                ))}
                            </select>
                        </Field>
                    )}
                    <button type="submit" className={buttonClass}>
                        Show
                    </button>
                </Form>
            )}

            {isStatement &&
                (report ? (
                    <Card
                        title={report.title}
                        actions={
                            <>
                                <a href={exportUrl('pdf')} className={secondaryButtonClass}>
                                    PDF
                                </a>
                                <a href={exportUrl('xlsx')} className={secondaryButtonClass}>
                                    Excel
                                </a>
                            </>
                        }
                    >
                        {report.details.map((detail) => (
                            <p key={detail} className="text-sm text-muted">
                                {detail}
                            </p>
                        ))}
                        <div className="mt-3">
                            <ReportTable report={report} />
                        </div>
                        {tab === 'trial-balance' && (
                            <p className="mt-3 text-xs text-faint">
                                For one account's entries, open the{' '}
                                <Link href={`/accounting/reports/general-ledger${keptQuery}`} className="underline">
                                    general ledger
                                </Link>
                                .
                            </p>
                        )}
                    </Card>
                ) : (
                    <Card>
                        <p className="text-sm text-muted">Choose an account to see its general ledger.</p>
                    </Card>
                ))}

            {(tab === 'receivables-aging' || tab === 'payables-aging') && (
                <Card>
                    <p className="text-sm font-medium text-ink">Not available yet</p>
                    <p className="text-sm text-muted">
                        {tab === 'receivables-aging' ? 'What clients owe' : 'What we owe vendors'}, by age, will show
                        here once the aging report is added to the ledger.
                    </p>
                </Card>
            )}

            {tab === 'budget-vs-actual' && (
                <>
                    <Form action="/accounting/reports/budget-vs-actual" method="get" className="flex items-end gap-3">
                        <Field label="Budget">
                            <select name="budget_id" defaultValue={budget?.id ?? ''} className={inputClass}>
                                {budgets.map((b) => (
                                    <option key={b.id} value={b.id}>
                                        {b.name}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <button type="submit" className={buttonClass}>
                            Show
                        </button>
                    </Form>
                    {budget ? (
                        <Card
                            title={budget.name}
                            actions={
                                <>
                                    <a
                                        href={`/accounting/budgets/${budget.id}/export?format=pdf`}
                                        className={secondaryButtonClass}
                                    >
                                        PDF
                                    </a>
                                    <a
                                        href={`/accounting/budgets/${budget.id}/export?format=xlsx`}
                                        className={secondaryButtonClass}
                                    >
                                        Excel
                                    </a>
                                </>
                            }
                        >
                            <BudgetVariance lines={budget.lines} />
                        </Card>
                    ) : (
                        <Card>
                            <p className="text-sm font-medium text-ink">No budgets yet</p>
                            <p className="text-sm text-muted">
                                <Link href="/accounting/budgets" className="underline">
                                    Add a budget
                                </Link>{' '}
                                to compare it with actual figures.
                            </p>
                        </Card>
                    )}
                </>
            )}
        </AppLayout>
    );
}
