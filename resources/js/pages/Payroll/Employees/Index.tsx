import { Form, Link } from '@inertiajs/react';

import { Card, Cell, Field, Table, buttonClass, humanize, inputClass } from '@/components/payroll/ui';
import PayrollLayout from '@/layouts/PayrollLayout';
import type { Employee, Person, Unit } from '@/types/payroll';

interface Props {
    employees: Employee[];
    people: Person[];
    units: Unit[];
}

export default function EmployeesIndex({ employees, units }: Props) {
    return (
        <PayrollLayout
            title="Employees"
            description="One person can be employed by both units, with a separate salary in each."
        >
            <Card title={`${employees.length} people`}>
                <Table head={['No.', 'Name', 'Type', 'Joined', 'EPF no.', 'Payslip by', 'Status']}>
                    {employees.map((employee) => (
                        <tr key={employee.id}>
                            <Cell>{employee.employee_no}</Cell>
                            <Cell>
                                <Link
                                    href={`/payroll/employees/${employee.id}`}
                                    className="font-medium text-[var(--unit)] hover:underline"
                                >
                                    {employee.full_name}
                                </Link>
                            </Cell>
                            <Cell>{humanize(employee.employee_type)}</Cell>
                            <Cell>{employee.joined_on}</Cell>
                            <Cell>{employee.epf_number ?? '—'}</Cell>
                            <Cell>{humanize(employee.payslip_channel)}</Cell>
                            <Cell>{employee.last_working_day ? `Leaving ${employee.last_working_day}` : 'Active'}</Cell>
                        </tr>
                    ))}
                </Table>
            </Card>

            <Card title="Add a person">
                <Form action="/payroll/employees" method="post" resetOnSuccess className="grid gap-4 md:grid-cols-4">
                    {({ errors, processing }) => (
                        <>
                            <Field label="Employee no." error={errors.employee_no}>
                                <input name="employee_no" className={inputClass} />
                            </Field>
                            <Field label="Full name" error={errors.full_name} className="md:col-span-2">
                                <input name="full_name" className={inputClass} />
                            </Field>
                            <Field label="Name with initials" error={errors.name_with_initials}>
                                <input name="name_with_initials" className={inputClass} />
                            </Field>
                            <Field label="NIC" error={errors.nic}>
                                <input name="nic" className={inputClass} />
                            </Field>
                            <Field label="EPF no." error={errors.epf_number}>
                                <input name="epf_number" className={inputClass} />
                            </Field>
                            <Field label="Joined on" error={errors.joined_on}>
                                <input name="joined_on" type="date" className={inputClass} />
                            </Field>
                            <Field label="Type" error={errors.employee_type}>
                                <select name="employee_type" className={inputClass} defaultValue="permanent">
                                    {['permanent', 'probation', 'contract', 'intern', 'staff_mentor'].map((type) => (
                                        <option key={type} value={type}>
                                            {humanize(type)}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label="Bank" error={errors.bank_name}>
                                <input name="bank_name" className={inputClass} />
                            </Field>
                            <Field label="Bank code" error={errors.bank_code}>
                                <input name="bank_code" className={inputClass} />
                            </Field>
                            <Field label="Branch code" error={errors.branch_code}>
                                <input name="branch_code" className={inputClass} />
                            </Field>
                            <Field label="Account no." error={errors.account_number}>
                                <input name="account_number" className={inputClass} />
                            </Field>
                            <Field label="Email" error={errors.email}>
                                <input name="email" type="email" className={inputClass} />
                            </Field>
                            <Field label="WhatsApp no." error={errors.whatsapp_number}>
                                <input name="whatsapp_number" className={inputClass} />
                            </Field>
                            <Field label="Send payslip by" error={errors.payslip_channel}>
                                <select name="payslip_channel" className={inputClass} defaultValue="email">
                                    <option value="email">Email</option>
                                    <option value="whatsapp">WhatsApp</option>
                                    <option value="both">Both</option>
                                </select>
                            </Field>
                            <Field label="Fingerprint device ID" error={errors.attendance_device_user_id}>
                                <input name="attendance_device_user_id" className={inputClass} />
                            </Field>
                            <div className="flex items-end md:col-span-4">
                                <button type="submit" disabled={processing} className={buttonClass}>
                                    Add person
                                </button>
                                <span className="ml-3 text-xs text-muted">
                                    Next, open their record to add an employment in{' '}
                                    {units.map((u) => u.code).join(' or ')} and a salary.
                                </span>
                            </div>
                        </>
                    )}
                </Form>
            </Card>
        </PayrollLayout>
    );
}
