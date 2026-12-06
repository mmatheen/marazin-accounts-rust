import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import {
    Button,
    Cell,
    Empty,
    Field,
    FilterBar,
    Input,
    Modal,
    ModalFooter,
    NameCell,
    PageHeader,
    Panel,
    Row,
    Select,
    Table,
} from '@/components/academy/kit';
import { convert } from '@/components/academy/forms';
import AcademyLayout from '@/layouts/AcademyLayout';
import type { Paginated, Student } from '@/types/academy';

interface Props {
    students: Paginated<Student>;
    search: string;
}

export default function StudentsIndex({ students, search }: Props) {
    const [adding, setAdding] = useState(false);

    return (
        <AcademyLayout title="Students">
            <PageHeader
                title="Students"
                description="Everyone who has enrolled with the Academy, with their receipts and balances."
                actions={
                    <Button variant="primary" onClick={() => setAdding(true)}>
                        Add student
                    </Button>
                }
            />

            <Panel flush>
                <FilterBar count={`${students.total} ${students.total === 1 ? 'student' : 'students'}`}>
                    <Form action="/academy/students" method="get" className="flex w-full max-w-xs gap-2">
                        <Input name="search" defaultValue={search} placeholder="Name, student number or phone" />
                    </Form>
                </FilterBar>
                {students.data.length === 0 ? (
                    <Empty
                        title={search ? 'No students match that search' : 'No students yet'}
                        hint={
                            search
                                ? 'Try a name, a student number or a phone number.'
                                : 'Add a student, then enrol them in a batch.'
                        }
                    />
                ) : (
                    <Table head={['Student', 'Phone', 'Email', 'NIC']}>
                        {students.data.map((student) => (
                            <Row key={student.id}>
                                <NameCell
                                    href={`/academy/students/${student.id}`}
                                    name={student.name}
                                    sub={student.student_no}
                                />
                                <Cell>{student.phone ?? '—'}</Cell>
                                <Cell>{student.email ?? '—'}</Cell>
                                <Cell>{student.nic ?? '—'}</Cell>
                            </Row>
                        ))}
                    </Table>
                )}
                {students.last_page > 1 && (
                    <nav className="flex flex-wrap gap-1 border-t border-rule px-4 py-3 text-sm">
                        {students.links.map((link, index) =>
                            link.url ? (
                                <Link
                                    key={index}
                                    href={link.url}
                                    className={`rounded px-2 py-1 ${link.active ? 'bg-sunken font-medium text-ink' : 'text-muted'}`}
                                    dangerouslySetInnerHTML={{ __html: link.label }}
                                />
                            ) : (
                                <span
                                    key={index}
                                    className="px-2 py-1 text-faint"
                                    dangerouslySetInnerHTML={{ __html: link.label }}
                                />
                            ),
                        )}
                    </nav>
                )}
            </Panel>

            <Modal open={adding} onClose={() => setAdding(false)} title="Add student">
                <Form action="/academy/students" method="post" transform={convert({ bools: ['email_receipts'] })}>
                    {({ errors, processing }) => (
                        <>
                            <div className="grid gap-4 sm:grid-cols-2">
                                <Field label="Full name" error={errors.name} className="sm:col-span-2">
                                    <Input name="name" autoFocus />
                                </Field>
                                <Field
                                    label="Mobile"
                                    hint="With the country code, e.g. +94771234567. Receipts go here by SMS."
                                    error={errors.phone}
                                >
                                    <Input name="phone" inputMode="tel" />
                                </Field>
                                <Field label="Email" error={errors.email}>
                                    <Input name="email" type="email" />
                                </Field>
                                <Field label="NIC" error={errors.nic}>
                                    <Input name="nic" />
                                </Field>
                                <Field label="Email receipts too?" error={errors.email_receipts}>
                                    <Select name="email_receipts" defaultValue="false">
                                        <option value="false">No, SMS only</option>
                                        <option value="true">Yes</option>
                                    </Select>
                                </Field>
                            </div>
                            <ModalFooter>
                                <Button onClick={() => setAdding(false)}>Cancel</Button>
                                <Button type="submit" variant="primary" disabled={processing}>
                                    Add student
                                </Button>
                            </ModalFooter>
                        </>
                    )}
                </Form>
            </Modal>
        </AcademyLayout>
    );
}
