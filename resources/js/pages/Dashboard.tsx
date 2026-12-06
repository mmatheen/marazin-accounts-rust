import { Link, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import {
    Badge,
    Figure,
    FigureStrip,
    PageHeader,
    Panel,
    StatusBadge,
    Stepper,
    Table,
    UnitTag,
    cx,
    formatLkr,
} from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { PayrollRun } from '@/types/payroll';

interface UnitPayroll {
    business_unit_id: number;
    current: PayrollRun | null;
    previous: PayrollRun | null;
}

interface UnitMonth {
    business_unit_id: number;
    revenue: string | null;
    net_profit: string | null;
}

interface Finance {
    units: UnitMonth[];
    bank_and_cash: string | null;
    outstanding: string | null;
}

interface Props {
    name: string;
    month: string;
    previous_month: string;
    waiting: number;
    payroll: UnitPayroll[];
    people: number;
    finance: Finance | null;
}

const steps = ['Draft', 'Calculated', 'Approved', 'Locked'] as const;
const progress: Record<string, number> = {
    draft: 1,
    rejected: 1,
    calculated: 2,
    pending_approval: 2,
    approved: 3,
    locked: 4,
};

function monthLabel(date: string, style: 'long' | 'short' = 'long'): string {
    const [year, month] = date.split('-').map(Number);
    return new Date(Date.UTC(year, month - 1, 1)).toLocaleDateString('en-GB', {
        month: style,
        year: 'numeric',
        timeZone: 'UTC',
    });
}

function addMonth(date: string): string {
    const [year, month] = date.split('-').map(Number);
    return month === 12 ? `${year + 1}-01` : `${year}-${String(month + 1).padStart(2, '0')}`;
}

const sum = (runs: (PayrollRun | null)[], pick: (run: PayrollRun) => string) =>
    runs.reduce((total, run) => total + (run ? Number(pick(run)) : 0), 0);

function useGreeting(name: string): string {
    const first = name.split(' ')[0];
    const [greeting, setGreeting] = useState(`Welcome, ${first}`);
    useEffect(() => {
        const hour = new Date().getHours();
        setGreeting(`Good ${hour < 12 ? 'morning' : hour < 17 ? 'afternoon' : 'evening'}, ${first}`);
    }, [first]);
    return greeting;
}

export default function Dashboard({ name, month, previous_month, waiting, payroll, people, finance }: Props) {
    const { units = [], unit } = usePage().props;
    const greeting = useGreeting(name);
    const unitOf = (id: number) => units.find((candidate) => candidate.id === id);
    const scope = unit ? (unitOf(unit)?.name ?? '') : units.length > 1 ? 'All units' : (units[0]?.name ?? '');
    const lastLocked = payroll.map((row) => (row.previous?.status === 'locked' ? row.previous : null));
    const due = addMonth(previous_month);
    const showUnits = !unit && units.length > 1;

    const attention = [
        waiting > 0 && {
            text: `${waiting} approval${waiting === 1 ? '' : 's'} waiting for you`,
            tone: 'warn',
            href: undefined,
        },
        ...payroll
            .filter((row) => row.current?.status === 'rejected')
            .map((row) => ({
                text: `${monthLabel(month)} payroll for ${unitOf(row.business_unit_id)?.name ?? 'a unit'} was returned`,
                tone: 'bad',
                href: `/payroll/runs/${row.current?.id}`,
            })),
    ].filter((item): item is { text: string; tone: string; href: string | undefined } => Boolean(item));

    return (
        <AppLayout>
            <PageHeader title={greeting} description={`${monthLabel(month)} · ${scope}`} />

            {finance && <FinanceStrip finance={finance} unit={unit ?? null} />}

            <FigureStrip>
                <Figure label="People on payroll" value={people} sub="Active employment this month" />
                <Figure
                    label={`Net pay, ${monthLabel(previous_month, 'short')}`}
                    value={formatLkr(sum(lastLocked, (run) => run.net_pay))}
                    sub={lastLocked.some(Boolean) ? 'Locked runs' : 'No locked run yet'}
                />
                <Figure
                    label={`Employer cost, ${monthLabel(previous_month, 'short')}`}
                    value={formatLkr(sum(lastLocked, (run) => run.employer_cost))}
                    sub="Gross + EPF 12% + ETF 3%"
                />
                <Figure label="Waiting for you" value={waiting} sub={waiting ? 'approvals' : 'Nothing to approve'} />
            </FigureStrip>

            {payroll.length > 0 && (
                <div className="grid gap-6 xl:grid-cols-[1.6fr_1fr]">
                    <Panel title={`${monthLabel(month)} payroll`} flush>
                        <ul>
                            {payroll.map(({ business_unit_id, current }) => (
                                <li
                                    key={business_unit_id}
                                    className="flex flex-col gap-3 border-b border-rule px-4 py-4 last:border-b-0"
                                >
                                    <div className="flex flex-wrap items-center justify-between gap-2">
                                        <div className="flex items-center gap-3">
                                            <UnitTag unit={unitOf(business_unit_id)} />
                                            {current ? (
                                                <StatusBadge value={current.status} />
                                            ) : (
                                                <Badge>Not started</Badge>
                                            )}
                                        </div>
                                        <div className="flex items-center gap-4">
                                            {current && current.headcount > 0 && (
                                                <span className="text-sm text-muted">
                                                    Net{' '}
                                                    <span className="font-medium text-ink tabular-nums">
                                                        {formatLkr(current.net_pay)}
                                                    </span>
                                                </span>
                                            )}
                                            <Link
                                                href={current ? `/payroll/runs/${current.id}` : '/payroll/runs'}
                                                className="text-sm font-medium text-[var(--unit)] hover:underline"
                                            >
                                                {current ? 'Open run' : 'Start run'}
                                            </Link>
                                        </div>
                                    </div>
                                    <Stepper steps={steps} done={current ? (progress[current.status] ?? 0) : 0} />
                                </li>
                            ))}
                        </ul>
                    </Panel>

                    <Panel title="Needs attention" flush>
                        <ul className="text-sm">
                            {attention.map((item) => {
                                const content = (
                                    <>
                                        <span
                                            className={cx(
                                                'mt-1.5 size-2 shrink-0 rounded-full',
                                                item.tone === 'bad' ? 'bg-bad' : 'bg-warn',
                                            )}
                                        />
                                        <span>{item.text}</span>
                                    </>
                                );
                                return (
                                    <li key={item.text} className="border-b border-rule">
                                        {item.href ? (
                                            <Link
                                                href={item.href}
                                                className="flex items-start gap-3 px-4 py-3 hover:bg-sunken"
                                            >
                                                {content}
                                            </Link>
                                        ) : (
                                            <div className="flex items-start gap-3 px-4 py-3">{content}</div>
                                        )}
                                    </li>
                                );
                            })}
                            <li className="px-4 py-3">
                                <div className="mb-2 text-[13px] font-medium text-muted">
                                    Statutory payments for {monthLabel(previous_month, 'short')}
                                </div>
                                <dl className="grid grid-cols-[1fr_auto_auto] gap-x-4 gap-y-1.5 text-[13px]">
                                    <dt>APIT</dt>
                                    <dd className="num">{formatLkr(sum(lastLocked, (run) => run.apit))}</dd>
                                    <dd className="text-muted">by 15 {monthLabel(due, 'short')}</dd>
                                    <dt>EPF (8% + 12%)</dt>
                                    <dd className="num">
                                        {formatLkr(
                                            sum(lastLocked, (run) => run.epf_employee) +
                                                sum(lastLocked, (run) => run.epf_employer),
                                        )}
                                    </dd>
                                    <dd className="text-muted">by end {monthLabel(due, 'short')}</dd>
                                    <dt>ETF (3%)</dt>
                                    <dd className="num">{formatLkr(sum(lastLocked, (run) => run.etf))}</dd>
                                    <dd className="text-muted">by end {monthLabel(due, 'short')}</dd>
                                </dl>
                            </li>
                        </ul>
                    </Panel>
                </div>
            )}

            {payroll.length > 0 && (
                <Panel title="Payroll cost by unit" className="mt-6" flush>
                    <Table>
                        <thead>
                            <tr>
                                {showUnits && <th>Business unit</th>}
                                <th>Month</th>
                                <th className="num">People</th>
                                <th className="num">Gross pay</th>
                                <th className="num">EPF 12%</th>
                                <th className="num">ETF 3%</th>
                                <th className="num">Employer cost</th>
                                <th className="num">Net pay</th>
                            </tr>
                        </thead>
                        <tbody>
                            {payroll.flatMap((row) =>
                                (
                                    [
                                        [month, row.current],
                                        [previous_month, row.previous],
                                    ] as const
                                ).map(([period, run], index) => (
                                    <tr key={`${row.business_unit_id}-${period}`}>
                                        {showUnits && (
                                            <td>{index === 0 && <UnitTag unit={unitOf(row.business_unit_id)} />}</td>
                                        )}
                                        <td className="whitespace-nowrap">
                                            {monthLabel(period, 'short')}{' '}
                                            {run && run.status !== 'locked' && (
                                                <span className="text-xs text-faint">(not final)</span>
                                            )}
                                        </td>
                                        <td className="num">{run?.headcount ?? '—'}</td>
                                        <td className="num">{formatLkr(run?.gross_earnings)}</td>
                                        <td className="num">{formatLkr(run?.epf_employer)}</td>
                                        <td className="num">{formatLkr(run?.etf)}</td>
                                        <td className="num font-medium">{formatLkr(run?.employer_cost)}</td>
                                        <td className="num">{formatLkr(run?.net_pay)}</td>
                                    </tr>
                                )),
                            )}
                        </tbody>
                    </Table>
                </Panel>
            )}
        </AppLayout>
    );
}

function FinanceStrip({ finance, unit }: { finance: Finance; unit: number | null }) {
    const rows = finance.units.filter((row) => unit === null || row.business_unit_id === unit);
    const total = (pick: (row: UnitMonth) => string | null) => {
        const values = rows.map(pick).filter((value): value is string => value !== null);
        return values.length ? formatLkr(values.reduce((sum, value) => sum + Number(value), 0)) : '—';
    };
    const profit = rows.reduce((sum, row) => sum + Number(row.net_profit ?? 0), 0);
    const companyWide = unit === null ? undefined : 'Company total, all your units';
    return (
        <FigureStrip>
            <Figure
                label="Cash and bank"
                value={finance.bank_and_cash === null ? '—' : formatLkr(finance.bank_and_cash)}
                sub={companyWide ?? 'All accounts today'}
            />
            <Figure
                label="Owed to us"
                value={finance.outstanding === null ? '—' : formatLkr(finance.outstanding)}
                sub={companyWide ?? 'Unpaid invoices and fees'}
            />
            <Figure label="Income this month" value={total((row) => row.revenue)} sub="Month to date" />
            <Figure
                label="Profit this month"
                value={<span className={profit < 0 ? 'text-bad' : ''}>{total((row) => row.net_profit)}</span>}
                sub={
                    <Link href="/accounting/reports" className="hover:underline">
                        Financial reports
                    </Link>
                }
            />
        </FigureStrip>
    );
}
