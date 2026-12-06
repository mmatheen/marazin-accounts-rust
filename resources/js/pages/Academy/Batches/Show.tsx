import {
    Cell,
    Empty,
    Figure,
    Figures,
    Money,
    NameCell,
    PageHeader,
    Panel,
    Row,
    StatusBadge,
    Table,
    Tabs,
    formatCents,
    formatDate,
    humanize,
    useTab,
} from '@/components/academy/kit';
import AcademyLayout from '@/layouts/AcademyLayout';
import type { Batch, Course, EnrolmentStatus, Payment } from '@/types/academy';

interface BatchStudent {
    enrolment_id: number;
    student_id: number;
    student: string;
    status: EnrolmentStatus;
    invoice_number: string;
    revenue_cents: number;
    revenue_billed_cents: number;
    revenue_recognised_cents: number;
    collected_cents: number;
}

interface Props {
    batch: Batch;
    course: Course;
    students: BatchStudent[];
    receipts: Payment[];
}

const tabs = ['earned', 'cash'] as const;

export default function BatchShow({ batch, course, students, receipts }: Props) {
    const [tab, setTab] = useTab(tabs, 'earned');
    const sum = (pick: (row: BatchStudent) => number) => students.reduce((total, row) => total + pick(row), 0);
    const earned = sum((row) => row.revenue_recognised_cents);
    const billed = sum((row) => row.revenue_billed_cents);
    const collected = sum((row) => row.collected_cents);
    const active = students.filter((row) => row.status === 'active').length;

    return (
        <AcademyLayout title={batch.code}>
            <PageHeader
                back={{ href: '/academy/courses', label: 'Courses and batches' }}
                title={batch.code}
                description={`${course.name}, ${formatDate(batch.starts_on)} to ${formatDate(batch.ends_on)}. Revenue is spread over ${batch.revenue_months} months.`}
            />

            <div className="space-y-6">
                <Figures>
                    <Figure label="Students" value={active} sub={`${students.length} enrolled in total`} />
                    <Figure label="Earned so far" value={<Money cents={earned} />} sub="Recognised revenue (accrual)" />
                    <Figure
                        label="Billed"
                        value={<Money cents={billed} />}
                        sub={`Deferred ${formatCents(billed - earned)}`}
                    />
                    <Figure
                        label="Collected"
                        value={<Money cents={collected} />}
                        sub="Course revenue received (cash)"
                    />
                </Figures>

                <div>
                    <Tabs
                        current={tab}
                        onChange={setTab}
                        tabs={[
                            { id: 'earned', label: 'Earned (accrual)' },
                            { id: 'cash', label: 'Cash', count: receipts.length },
                        ]}
                    />

                    {tab === 'earned' && (
                        <Panel flush>
                            {students.length === 0 ? (
                                <Empty title="No students in this batch yet" />
                            ) : (
                                <Table
                                    head={[
                                        'Student',
                                        'Status',
                                        { label: 'Course revenue', num: true },
                                        { label: 'Billed', num: true },
                                        { label: 'Earned', num: true },
                                        { label: 'Collected', num: true },
                                    ]}
                                >
                                    {students.map((row) => (
                                        <Row key={row.enrolment_id}>
                                            <NameCell
                                                href={`/academy/enrolments/${row.enrolment_id}`}
                                                name={row.student}
                                                sub={row.invoice_number}
                                            />
                                            <Cell>
                                                <StatusBadge status={row.status} />
                                            </Cell>
                                            <Cell num>
                                                <Money cents={row.revenue_cents} />
                                            </Cell>
                                            <Cell num>
                                                <Money cents={row.revenue_billed_cents} />
                                            </Cell>
                                            <Cell num>
                                                <Money cents={row.revenue_recognised_cents} />
                                            </Cell>
                                            <Cell num>
                                                <Money cents={row.collected_cents} mutedZero />
                                            </Cell>
                                        </Row>
                                    ))}
                                </Table>
                            )}
                        </Panel>
                    )}

                    {tab === 'cash' && (
                        <Panel flush>
                            {receipts.length === 0 ? (
                                <Empty title="No receipts yet" />
                            ) : (
                                <Table head={['Receipt', 'Received', 'Method', { label: 'Amount', num: true }]}>
                                    {receipts.map((payment) => (
                                        <Row key={payment.id}>
                                            <NameCell
                                                href={`/academy/enrolments/${payment.enrolment_id}`}
                                                name={payment.number}
                                            />
                                            <Cell>{formatDate(payment.received_on)}</Cell>
                                            <Cell>{humanize(payment.method)}</Cell>
                                            <Cell num>
                                                <Money cents={payment.amount_cents} />
                                            </Cell>
                                        </Row>
                                    ))}
                                </Table>
                            )}
                        </Panel>
                    )}
                </div>
            </div>
        </AcademyLayout>
    );
}
