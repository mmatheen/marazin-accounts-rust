import { router, useForm } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { useState } from 'react';

import { FieldGrid, UnitOptions, nameOf, toId, useDefaultUnit, useUnitScope } from '@/components/accounting/kit';
import {
    Badge,
    Button,
    Empty,
    Field,
    FilterBar,
    Input,
    Modal,
    PageHeader,
    Panel,
    Select,
    Table,
    UnitTag,
} from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Abilities, Client, Project, Unit } from '@/types/accounting';

export default function ProjectsIndex({
    projects,
    clients,
    units,
    can,
}: {
    projects: Project[];
    clients: Client[];
    units: Unit[];
    can: Abilities;
}) {
    const [adding, setAdding] = useState(false);
    const [search, setSearch] = useState('');
    const scoped = useUnitScope(projects);
    const shown = scoped.filter((project) => project.name.toLowerCase().includes(search.toLowerCase()));
    const form = useForm({ business_unit_id: useDefaultUnit(units), client_id: '', name: '' });
    const errors = form.errors as Record<string, string | undefined>;
    const submit = () => {
        form.transform((data) => ({
            business_unit_id: toId(data.business_unit_id),
            client_id: toId(data.client_id),
            name: data.name,
        }));
        form.post('/sales/projects', {
            onSuccess: () => {
                form.reset();
                setAdding(false);
            },
        });
    };

    return (
        <AppLayout>
            <PageHeader
                title="Projects"
                description="Client projects. Each project has its own cost centre, so its income and costs can be reported on."
                actions={
                    can.create && (
                        <Button variant="primary" icon={<Plus size={16} />} onClick={() => setAdding(true)}>
                            Add project
                        </Button>
                    )
                }
            />
            <Panel flush>
                <FilterBar count={`${shown.length} projects`}>
                    <Input
                        className="max-w-xs"
                        placeholder="Search projects"
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                    />
                </FilterBar>
                {shown.length === 0 ? (
                    <Empty title="No projects yet">Add a project to tag its invoices and costs.</Empty>
                ) : (
                    <Table head={['Project', 'Client', 'Unit', 'Status', '']}>
                        {shown.map((project) => (
                            <tr key={project.id}>
                                <td className="font-medium">{project.name}</td>
                                <td>{project.client_id ? nameOf(clients, project.client_id) : '—'}</td>
                                <td>
                                    <UnitTag unit={units.find((unit) => unit.id === project.business_unit_id)} />
                                </td>
                                <td>{project.is_active ? <Badge tone="ok">Active</Badge> : <Badge>Closed</Badge>}</td>
                                <td className="text-right">
                                    {can.create && (
                                        <Button
                                            size="sm"
                                            variant="ghost"
                                            onClick={() =>
                                                router.patch(
                                                    `/sales/projects/${project.id}`,
                                                    { is_active: !project.is_active },
                                                    { preserveScroll: true },
                                                )
                                            }
                                        >
                                            {project.is_active ? 'Close' : 'Reopen'}
                                        </Button>
                                    )}
                                </td>
                            </tr>
                        ))}
                    </Table>
                )}
            </Panel>
            <Modal
                open={adding}
                onClose={() => setAdding(false)}
                title="Add project"
                footer={
                    <>
                        <Button onClick={() => setAdding(false)}>Cancel</Button>
                        <Button variant="primary" disabled={form.processing} onClick={submit}>
                            Add project
                        </Button>
                    </>
                }
            >
                <div className="space-y-4">
                    <Field label="Name" error={errors.name}>
                        <Input value={form.data.name} onChange={(e) => form.setData('name', e.target.value)} />
                    </Field>
                    <FieldGrid>
                        <Field label="Unit" error={errors.business_unit_id}>
                            <Select
                                value={form.data.business_unit_id}
                                onChange={(e) => form.setData('business_unit_id', e.target.value)}
                            >
                                <UnitOptions units={units} />
                            </Select>
                        </Field>
                        <Field label="Client" error={errors.client_id}>
                            <Select
                                value={form.data.client_id}
                                onChange={(e) => form.setData('client_id', e.target.value)}
                            >
                                <option value="">No client</option>
                                {clients
                                    .filter(
                                        (client) =>
                                            !form.data.business_unit_id ||
                                            String(client.business_unit_id) === form.data.business_unit_id,
                                    )
                                    .map((client) => (
                                        <option key={client.id} value={client.id}>
                                            {client.name}
                                        </option>
                                    ))}
                            </Select>
                        </Field>
                    </FieldGrid>
                </div>
            </Modal>
        </AppLayout>
    );
}
