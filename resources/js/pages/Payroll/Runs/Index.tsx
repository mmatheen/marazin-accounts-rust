import { Form, Link } from '@inertiajs/react';

import {
    Badge,
    Card,
    Cell,
    Field,
    PersonSelect,
    Table,
    UnitSelect,
    buttonClass,
    formatMoney,
    formatMonth,
    humanize,
    inputClass,
    unitCode,
} from '@/components/payroll/ui';
import PayrollLayout from '@/layouts/PayrollLayout';
import type { PayrollRun, Person, RunKind, Unit } from '@/types/payroll';

interface Props {
    runs: PayrollRun[];
    people: Person[];
    units: Unit[];
}

const kinds: RunKind[] = ['regular', 'bonus', 'arrears', 'final_settlement', 'correction'];

export default function RunsIndex({ runs, people, units }: Props) {
    return (
        <PayrollLayout
            title="Payroll runs"
            description="One run per unit per month, plus off-cycle runs for bonuses, arrears and final settlements."
        >
            <Card title="Start a run">
                <Form action="/payroll/runs" method="post" className="grid gap-3 md:grid-cols-6">
                    {({ errors, processing }) => (
                        <>
                            <Field label="Unit" error={errors.business_unit_id}>
                                <UnitSelect units={units} />
                            </Field>
                            <Field label="Month" error={errors.period}>
                                <input name="period" type="month" className={inputClass} />
                            </Field>
                            <Field label="Kind" error={errors.kind}>
                                <select name="kind" className={inputClass} defaultValue="regular">
                                    {kinds.map((kind) => (
                                        <option key={kind} value={kind}>
                                            {humanize(kind)}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label="Pay date (optional)" error={errors.pay_date}>
                                <input name="pay_date" type="date" className={inputClass} />
                            </Field>
                            <Field label="Leaver (final settlement)" error={errors.employee_id}>
                                <PersonSelect people={people} optional />
                            </Field>
                            <div className="flex items-end">
                                <button type="submit" disabled={processing} className={buttonClass}>
                                    Start run
                                </button>
                            </div>
                        </>
                    )}
                </Form>
            </Card>

            <Card title="Runs">
                <Table head={['Month', 'Unit', 'Kind', 'People', 'Gross', 'Net pay', 'Employer cost', 'Status']}>
                    {runs.map((run) => (
                        <tr key={run.id}>
                            <Cell>
                                <Link
                                    href={`/payroll/runs/${run.id}`}
                                    className="font-medium text-[var(--unit)] hover:underline"
                                >
                                    {formatMonth(run.period)}
                                </Link>
                            </Cell>
                            <Cell>{unitCode(units, run.business_unit_id)}</Cell>
                            <Cell>{humanize(run.kind)}</Cell>
                            <Cell right>{run.headcount}</Cell>
                            <Cell right>{formatMoney(run.gross_earnings)}</Cell>
                            <Cell right>{formatMoney(run.net_pay)}</Cell>
                            <Cell right>{formatMoney(run.employer_cost)}</Cell>
                            <Cell>
                                <Badge value={run.status} />
                            </Cell>
                        </tr>
                    ))}
                </Table>
            </Card>
        </PayrollLayout>
    );
}
