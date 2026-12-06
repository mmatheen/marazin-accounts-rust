import { Form } from '@inertiajs/react';
import { useState } from 'react';

import {
    Badge,
    Button,
    Cell,
    Empty,
    Field,
    Input,
    Modal,
    ModalFooter,
    Money,
    PageHeader,
    Panel,
    Row,
    Select,
    Table,
    formatDate,
} from '@/components/academy/kit';
import { convert } from '@/components/academy/forms';
import AcademyLayout from '@/layouts/AcademyLayout';
import type { SalesAgent, SalesTarget } from '@/types/academy';

interface Props {
    agents: SalesAgent[];
    targets: SalesTarget[];
}

export default function SalesAgentsIndex({ agents, targets }: Props) {
    const [dialog, setDialog] = useState<'agent' | 'target' | null>(null);
    const close = () => setDialog(null);
    const agentName = (id: number) => agents.find((a) => a.id === id)?.name ?? `#${id}`;

    return (
        <AcademyLayout title="Sales agents">
            <PageHeader
                title="Sales agents"
                description="Agents who bring in students, and the targets their commission is measured against. Agents can't see their own targets."
                actions={
                    <>
                        <Button onClick={() => setDialog('target')} disabled={agents.length === 0}>
                            Set target
                        </Button>
                        <Button variant="primary" onClick={() => setDialog('agent')}>
                            Add sales agent
                        </Button>
                    </>
                }
            />

            <div className="space-y-6">
                <Panel title="Agents" flush>
                    {agents.length === 0 ? (
                        <Empty
                            title="No sales agents yet"
                            hint="Add an agent, then pick them when enrolling a student."
                        />
                    ) : (
                        <Table head={['Agent', 'Status', 'Targets']}>
                            {agents.map((agent) => (
                                <Row key={agent.id}>
                                    <Cell>
                                        <span className="font-medium text-ink">{agent.name}</span>
                                    </Cell>
                                    <Cell>
                                        {agent.active ? <Badge tone="ok">Active</Badge> : <Badge>Inactive</Badge>}
                                    </Cell>
                                    <Cell>{targets.filter((t) => t.sales_agent_id === agent.id).length}</Cell>
                                </Row>
                            ))}
                        </Table>
                    )}
                </Panel>

                <Panel title="Targets" flush>
                    {targets.length === 0 ? (
                        <Empty title="No targets yet" />
                    ) : (
                        <Table
                            head={[
                                'Agent',
                                'Period',
                                { label: 'Target', num: true },
                                { label: 'Base rate', num: true },
                                { label: 'Bonus rate', num: true },
                            ]}
                        >
                            {targets.map((target) => (
                                <Row key={target.id}>
                                    <Cell>{agentName(target.sales_agent_id)}</Cell>
                                    <Cell>
                                        {formatDate(target.starts_on)} to {formatDate(target.ends_on)}
                                    </Cell>
                                    <Cell num>
                                        <Money cents={target.target_cents} />
                                    </Cell>
                                    <Cell num>{target.base_rate_bps / 100}%</Cell>
                                    <Cell num>{target.bonus_rate_bps / 100}%</Cell>
                                </Row>
                            ))}
                        </Table>
                    )}
                </Panel>
            </div>

            <Modal open={dialog === 'agent'} onClose={close} title="Add sales agent">
                <Form action="/academy/sales-agents" method="post" onSuccess={close}>
                    {({ errors, processing }) => (
                        <>
                            <Field label="Name" error={errors.name}>
                                <Input name="name" />
                            </Field>
                            <ModalFooter>
                                <Button onClick={close}>Cancel</Button>
                                <Button type="submit" variant="primary" disabled={processing}>
                                    Add sales agent
                                </Button>
                            </ModalFooter>
                        </>
                    )}
                </Form>
            </Modal>

            <Modal open={dialog === 'target'} onClose={close} title="Set target">
                <Form
                    action="/academy/sales-targets"
                    method="post"
                    transform={convert({
                        ints: ['sales_agent_id'],
                        cents: ['target_cents'],
                        percent: ['base_rate_bps', 'bonus_rate_bps'],
                    })}
                    onSuccess={close}
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="grid gap-4 sm:grid-cols-2">
                                <Field label="Agent" error={errors.sales_agent_id} className="sm:col-span-2">
                                    <Select name="sales_agent_id" defaultValue="">
                                        <option value="" disabled>
                                            Choose an agent
                                        </option>
                                        {agents.map((agent) => (
                                            <option key={agent.id} value={agent.id}>
                                                {agent.name}
                                            </option>
                                        ))}
                                    </Select>
                                </Field>
                                <Field label="From" error={errors.starts_on}>
                                    <Input name="starts_on" type="date" />
                                </Field>
                                <Field label="To" error={errors.ends_on}>
                                    <Input name="ends_on" type="date" />
                                </Field>
                                <Field
                                    label="Target collections (LKR)"
                                    error={errors.target_cents}
                                    className="sm:col-span-2"
                                >
                                    <Input name="target_cents" inputMode="decimal" />
                                </Field>
                                <Field label="Base rate (%)" hint="Below target." error={errors.base_rate_bps}>
                                    <Input name="base_rate_bps" inputMode="decimal" />
                                </Field>
                                <Field
                                    label="Bonus rate (%)"
                                    hint="At or above target, on everything."
                                    error={errors.bonus_rate_bps}
                                >
                                    <Input name="bonus_rate_bps" inputMode="decimal" />
                                </Field>
                            </div>
                            <ModalFooter>
                                <Button onClick={close}>Cancel</Button>
                                <Button type="submit" variant="primary" disabled={processing}>
                                    Set target
                                </Button>
                            </ModalFooter>
                        </>
                    )}
                </Form>
            </Modal>
        </AcademyLayout>
    );
}
