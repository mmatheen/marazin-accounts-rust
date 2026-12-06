import { useState } from 'react';

import {
    Card,
    Field,
    formatMonth,
    humanize,
    inputClass,
    secondaryButtonClass,
    unitCode,
} from '@/components/payroll/ui';
import PayrollLayout from '@/layouts/PayrollLayout';
import type { PayrollRun, Person, Unit } from '@/types/payroll';

interface Props {
    runs: PayrollRun[];
    people: Person[];
    units: Unit[];
}

function lastMonth(): string {
    const date = new Date();
    date.setDate(1);
    date.setMonth(date.getMonth() - 1);
    return date.toISOString().slice(0, 7);
}

export default function ReportsIndex({ runs, people, units }: Props) {
    const [period, setPeriod] = useState(lastMonth());
    const [year, setYear] = useState(String(new Date().getFullYear()));
    const [employee, setEmployee] = useState(String(people[0]?.id ?? ''));
    const [run, setRun] = useState(String(runs[0]?.id ?? ''));

    const link = (href: string, label: string) => (
        <a key={href} href={href} className={secondaryButtonClass}>
            {label}
        </a>
    );

    return (
        <PayrollLayout
            title="Statutory returns and reports"
            description="EPF, ETF and APIT returns and payroll reports from locked runs."
        >
            <Card title="Monthly">
                <div className="mb-4 max-w-48">
                    <Field label="Month">
                        <input
                            type="month"
                            value={period}
                            onChange={(e) => setPeriod(e.target.value)}
                            className={inputClass}
                        />
                    </Field>
                </div>
                <div className="flex flex-wrap gap-2">
                    {link(`/payroll/returns/epf?period=${period}&format=csv`, 'EPF return (Form C)')}
                    {link(`/payroll/returns/etf?period=${period}&format=csv`, 'ETF return')}
                    {link(`/payroll/returns/apit?period=${period}&format=csv`, 'APIT schedule')}
                    {link(`/payroll/reports/cost?period=${period}&format=csv`, 'Cost by unit and department')}
                    {link(`/payroll/reports/statutory?period=${period}&format=csv`, 'Statutory summary')}
                </div>
                <p className="mt-3 text-xs text-muted">
                    Returns cover locked runs of both units for the month. The year-to-date report below runs to this
                    month.
                </p>
            </Card>

            <Card title="Payroll register">
                <div className="flex flex-wrap items-end gap-3">
                    <Field label="Locked run">
                        <select value={run} onChange={(e) => setRun(e.target.value)} className={inputClass}>
                            {runs.map((r) => (
                                <option key={r.id} value={r.id}>
                                    {unitCode(units, r.business_unit_id)} · {formatMonth(r.period)} · {humanize(r.kind)}
                                </option>
                            ))}
                        </select>
                    </Field>
                    {run && link(`/payroll/reports/register?run=${run}&format=csv`, 'Download register')}
                </div>
            </Card>

            <Card title="Balances and year to date">
                <div className="mb-4 flex flex-wrap gap-3">
                    <Field label="Year">
                        <input
                            value={year}
                            onChange={(e) => setYear(e.target.value)}
                            className={`${inputClass} w-24`}
                        />
                    </Field>
                    <Field label="Person">
                        <select value={employee} onChange={(e) => setEmployee(e.target.value)} className={inputClass}>
                            {people.map((p) => (
                                <option key={p.id} value={p.id}>
                                    {p.name} ({p.employee_no})
                                </option>
                            ))}
                        </select>
                    </Field>
                </div>
                <div className="flex flex-wrap gap-2">
                    {link('/payroll/reports/loans?format=csv', 'Loan balances')}
                    {link(`/payroll/reports/leave?year=${year}&format=csv`, 'Leave balances')}
                    {employee &&
                        link(
                            `/payroll/reports/ytd?employee=${employee}&period=${period}&format=csv`,
                            'Year to date for person',
                        )}
                    {employee &&
                        link(
                            `/payroll/employees/${employee}/apit-certificate?year=${year}`,
                            `APIT certificate ${year}/${(Number(year) + 1) % 100}`,
                        )}
                </div>
            </Card>
        </PayrollLayout>
    );
}
