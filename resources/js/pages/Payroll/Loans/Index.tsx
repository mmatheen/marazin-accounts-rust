import { Form } from '@inertiajs/react';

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
    humanize,
    inputClass,
    personName,
    secondaryButtonClass,
    unitCode,
} from '@/components/payroll/ui';
import PayrollLayout from '@/layouts/PayrollLayout';
import type { Person, StaffLoan, Unit } from '@/types/payroll';

interface Props {
    loans: StaffLoan[];
    people: Person[];
    units: Unit[];
}

export default function LoansIndex({ loans, people, units }: Props) {
    return (
        <PayrollLayout
            title="Loans and advances"
            description="Staff loans and salary advances, recovered from salary through payroll."
        >
            <Card title="New loan or advance">
                <Form action="/payroll/staff-loans" method="post" resetOnSuccess className="grid gap-3 md:grid-cols-6">
                    {({ errors, processing }) => (
                        <>
                            <Field label="Person" error={errors.employee_id} className="md:col-span-2">
                                <PersonSelect people={people} />
                            </Field>
                            <Field label="Unit" error={errors.business_unit_id}>
                                <UnitSelect units={units} />
                            </Field>
                            <Field label="Kind" error={errors.kind}>
                                <select name="kind" className={inputClass} defaultValue="loan">
                                    <option value="loan">Loan (instalments)</option>
                                    <option value="advance">Advance (next payroll)</option>
                                </select>
                            </Field>
                            <Field label="Amount" error={errors.amount}>
                                <input name="amount" inputMode="decimal" className={inputClass} />
                            </Field>
                            <Field label="Monthly instalment" error={errors.instalment}>
                                <input name="instalment" inputMode="decimal" className={inputClass} />
                            </Field>
                            <Field label="Recover from" error={errors.recover_from}>
                                <input name="recover_from" type="date" className={inputClass} />
                            </Field>
                            <Field label="Reason" error={errors.reason} className="md:col-span-4">
                                <input name="reason" className={inputClass} />
                            </Field>
                            <div className="flex items-end">
                                <button type="submit" disabled={processing} className={buttonClass}>
                                    Save
                                </button>
                            </div>
                        </>
                    )}
                </Form>
            </Card>

            <Card title="All loans and advances">
                <Table head={['Person', 'Unit', 'Kind', 'Amount', 'Instalment', 'Balance', 'Status', 'Paid out', '']}>
                    {loans.map((loan) => (
                        <tr key={loan.id}>
                            <Cell>{personName(people, loan.employee_id)}</Cell>
                            <Cell>{unitCode(units, loan.business_unit_id)}</Cell>
                            <Cell>{humanize(loan.kind)}</Cell>
                            <Cell right>{formatMoney(loan.amount)}</Cell>
                            <Cell right>{formatMoney(loan.instalment)}</Cell>
                            <Cell right>{formatMoney(loan.balance)}</Cell>
                            <Cell>
                                <Badge value={loan.status} />
                            </Cell>
                            <Cell>{loan.paid_out_on ?? '—'}</Cell>
                            <Cell>
                                <div className="flex gap-2">
                                    {loan.status === 'approved' && !loan.paid_out_on && (
                                        <Form action={`/payroll/staff-loans/${loan.id}`} method="patch">
                                            <input
                                                type="hidden"
                                                name="paid_out_on"
                                                value={new Date().toISOString().slice(0, 10)}
                                            />
                                            <button type="submit" className={secondaryButtonClass}>
                                                Mark paid out
                                            </button>
                                        </Form>
                                    )}
                                    {Number(loan.balance) > 0 && !loan.settle_in_full && (
                                        <Form action={`/payroll/staff-loans/${loan.id}`} method="patch">
                                            <input type="hidden" name="settle_in_full" value="true" />
                                            <button type="submit" className={secondaryButtonClass}>
                                                Settle next run
                                            </button>
                                        </Form>
                                    )}
                                </div>
                            </Cell>
                        </tr>
                    ))}
                </Table>
            </Card>
        </PayrollLayout>
    );
}
