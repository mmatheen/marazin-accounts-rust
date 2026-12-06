import { Form } from '@inertiajs/react';

import {
    Badge,
    Card,
    Cell,
    Field,
    PersonSelect,
    Table,
    buttonClass,
    inputClass,
    personName,
} from '@/components/payroll/ui';
import PayrollLayout from '@/layouts/PayrollLayout';
import type { LeaveRequest, LeaveType, Person } from '@/types/payroll';

interface Props {
    requests: LeaveRequest[];
    leave_types: LeaveType[];
    people: Person[];
}

export default function LeaveIndex({ requests, leave_types, people }: Props) {
    const typeName = (id: number) => leave_types.find((t) => t.id === id)?.name ?? `#${id}`;

    return (
        <PayrollLayout
            title="Leave"
            description="Leave requests and balances against each person's yearly entitlement."
        >
            <Card title="Record leave">
                <Form
                    action="/payroll/leave-requests"
                    method="post"
                    resetOnSuccess
                    className="grid gap-3 md:grid-cols-6"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field label="Person" error={errors.employee_id} className="md:col-span-2">
                                <PersonSelect people={people} />
                            </Field>
                            <Field label="Type" error={errors.leave_type_id}>
                                <select name="leave_type_id" className={inputClass} defaultValue={leave_types[0]?.id}>
                                    {leave_types.map((type) => (
                                        <option key={type.id} value={type.id}>
                                            {type.name}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label="From" error={errors.starts_on}>
                                <input name="starts_on" type="date" className={inputClass} />
                            </Field>
                            <Field label="To" error={errors.ends_on}>
                                <input name="ends_on" type="date" className={inputClass} />
                            </Field>
                            <Field label="Days" error={errors.days}>
                                <input name="days" inputMode="decimal" className={inputClass} placeholder="1 or 0.5" />
                            </Field>
                            <Field label="Reason" error={errors.reason} className="md:col-span-5">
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

            <Card title="Requests">
                <Table head={['Person', 'Type', 'From', 'To', 'Days', 'Reason', 'Status']}>
                    {requests.map((request) => (
                        <tr key={request.id}>
                            <Cell>{personName(people, request.employee_id)}</Cell>
                            <Cell>{typeName(request.leave_type_id)}</Cell>
                            <Cell>{request.starts_on}</Cell>
                            <Cell>{request.ends_on}</Cell>
                            <Cell right>{Number(request.days)}</Cell>
                            <Cell>{request.reason}</Cell>
                            <Cell>
                                <Badge value={request.status} />
                            </Cell>
                        </tr>
                    ))}
                </Table>
            </Card>
        </PayrollLayout>
    );
}
