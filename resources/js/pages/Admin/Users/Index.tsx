import { Form, Link, router } from '@inertiajs/react';
import { Plus, X } from 'lucide-react';
import { useState } from 'react';

import {
    Badge,
    Button,
    Checkbox,
    Empty,
    Field,
    Input,
    Modal,
    Panel,
    Select,
    Table,
    Tabs,
    Textarea,
    humanize,
} from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { BusinessUnit, Module } from '@/types/shared';

type Action = 'view' | 'create' | 'edit' | 'delete' | 'approve' | 'export' | 'print';

interface Assignment {
    id: number;
    role_id: number;
    business_unit_id: number | null;
}

interface UserRow {
    id: number;
    name: string;
    email: string;
    assignments: Assignment[];
}

interface Role {
    id: number;
    name: string;
    description: string | null;
    is_super_admin: boolean;
    permissions: { module: Module; action: Action }[];
}

interface Props {
    users: UserRow[];
    roles: Role[];
    units: BusinessUnit[];
    modules: Module[];
    actions: Action[];
    can: { create_users: boolean; edit_users: boolean; create_roles: boolean; edit_roles: boolean };
}

const moduleLabels: Partial<Record<Module, string>> = {
    audit_log: 'Audit log',
    ledger: 'Accounting (ledger)',
    billing: 'Sales and billing',
};

export default function UsersIndex({ users, roles, units, modules, actions, can }: Props) {
    const [tab, setTab] = useState<'users' | 'roles'>('users');
    const [adding, setAdding] = useState(false);
    const [addingRoleFor, setAddingRoleFor] = useState<UserRow | null>(null);
    const [newRole, setNewRole] = useState(false);

    const roleName = (id: number) => roles.find((role) => role.id === id)?.name ?? `Role ${id}`;
    const unitName = (id: number | null) =>
        id === null ? 'All units' : (units.find((unit) => unit.id === id)?.name ?? `Unit ${id}`);

    return (
        <AppLayout
            title="Users and roles"
            description="Only people listed here can sign in. Give each person a role in one business unit, or in every unit."
            actions={
                tab === 'users'
                    ? can.create_users && (
                          <Button variant="primary" icon={<Plus size={16} />} onClick={() => setAdding(true)}>
                              Add user
                          </Button>
                      )
                    : can.create_roles && (
                          <Button variant="primary" icon={<Plus size={16} />} onClick={() => setNewRole(true)}>
                              Add role
                          </Button>
                      )
            }
        >
            <Tabs
                value={tab}
                onChange={setTab}
                items={[
                    { value: 'users', label: `Users (${users.length})` },
                    { value: 'roles', label: 'Roles and permissions' },
                ]}
            />

            {tab === 'users' ? (
                <Panel flush>
                    <Table>
                        <thead>
                            <tr>
                                <th>Name</th>
                                <th>Roles</th>
                                <th />
                            </tr>
                        </thead>
                        <tbody>
                            {users.map((person) => (
                                <tr key={person.id}>
                                    <td>
                                        <div className="font-medium">{person.name}</div>
                                        <div className="text-[12.5px] text-muted">{person.email}</div>
                                    </td>
                                    <td>
                                        <div className="flex flex-wrap gap-1.5">
                                            {person.assignments.length === 0 && <Badge tone="warn">No role</Badge>}
                                            {person.assignments.map((assignment) => (
                                                <span
                                                    key={assignment.id}
                                                    className="inline-flex items-center gap-1 rounded bg-group-soft px-1.5 py-0.5 text-xs"
                                                >
                                                    {roleName(assignment.role_id)} ·{' '}
                                                    {unitName(assignment.business_unit_id)}
                                                    {can.edit_users && (
                                                        <Link
                                                            href={`/role-assignments/${assignment.id}`}
                                                            method="delete"
                                                            as="button"
                                                            preserveScroll
                                                            aria-label="Remove role"
                                                            className="text-muted hover:text-bad"
                                                        >
                                                            <X size={12} />
                                                        </Link>
                                                    )}
                                                </span>
                                            ))}
                                        </div>
                                    </td>
                                    <td className="text-right">
                                        {can.edit_users && (
                                            <Button size="sm" variant="ghost" onClick={() => setAddingRoleFor(person)}>
                                                Add role
                                            </Button>
                                        )}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                </Panel>
            ) : (
                <PermissionMatrix roles={roles} modules={modules} actions={actions} editable={can.edit_roles} />
            )}

            <Modal open={adding} onClose={() => setAdding(false)} title="Add user">
                <Form action="/users" method="post" onSuccess={() => setAdding(false)} className="flex flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <Field label="Full name" error={errors.name}>
                                <Input name="name" autoComplete="off" />
                            </Field>
                            <Field label="Email" error={errors.email}>
                                <Input name="email" type="email" autoComplete="off" />
                            </Field>
                            <Field
                                label="First password"
                                hint="At least 8 characters. Share it privately; they can change it from the key icon next to their name."
                                error={errors.password}
                            >
                                <Input name="password" type="password" autoComplete="new-password" />
                            </Field>
                            <RoleFields roles={roles} units={units} errors={errors} />
                            <div className="flex justify-end gap-2">
                                <Button onClick={() => setAdding(false)}>Cancel</Button>
                                <Button type="submit" variant="primary" disabled={processing}>
                                    Add user
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </Modal>

            <Modal
                open={addingRoleFor !== null}
                onClose={() => setAddingRoleFor(null)}
                title={`Add a role for ${addingRoleFor?.name ?? ''}`}
            >
                {addingRoleFor && (
                    <Form
                        action={`/users/${addingRoleFor.id}/role-assignments`}
                        method="post"
                        onSuccess={() => setAddingRoleFor(null)}
                        className="flex flex-col gap-4"
                    >
                        {({ errors, processing }) => (
                            <>
                                <RoleFields roles={roles} units={units} errors={errors} />
                                <div className="flex justify-end gap-2">
                                    <Button onClick={() => setAddingRoleFor(null)}>Cancel</Button>
                                    <Button type="submit" variant="primary" disabled={processing}>
                                        Add role
                                    </Button>
                                </div>
                            </>
                        )}
                    </Form>
                )}
            </Modal>

            <Modal open={newRole} onClose={() => setNewRole(false)} title="Add role">
                <Form action="/roles" method="post" onSuccess={() => setNewRole(false)} className="flex flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <Field label="Name" error={errors.name}>
                                <Input name="name" />
                            </Field>
                            <Field label="What this role is for (optional)" error={errors.description}>
                                <Textarea name="description" />
                            </Field>
                            <p className="text-sm text-muted">
                                The new role starts with no permissions. Tick them in the matrix after saving.
                            </p>
                            <div className="flex justify-end gap-2">
                                <Button onClick={() => setNewRole(false)}>Cancel</Button>
                                <Button type="submit" variant="primary" disabled={processing}>
                                    Add role
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </Modal>
        </AppLayout>
    );
}

function RoleFields({
    roles,
    units,
    errors,
}: {
    roles: Role[];
    units: BusinessUnit[];
    errors: Record<string, string | undefined>;
}) {
    return (
        <div className="grid gap-4 sm:grid-cols-2">
            <Field label="Role" error={errors.role_id}>
                <Select name="role_id" defaultValue="">
                    <option value="" disabled>
                        Choose a role
                    </option>
                    {roles.map((role) => (
                        <option key={role.id} value={role.id}>
                            {role.name}
                        </option>
                    ))}
                </Select>
            </Field>
            <Field label="Business unit" error={errors.business_unit_id}>
                <Select name="business_unit_id" defaultValue="">
                    <option value="">All units</option>
                    {units.map((unit) => (
                        <option key={unit.id} value={unit.id}>
                            {unit.name}
                        </option>
                    ))}
                </Select>
            </Field>
        </div>
    );
}

function PermissionMatrix({
    roles,
    modules,
    actions,
    editable,
}: {
    roles: Role[];
    modules: Module[];
    actions: Action[];
    editable: boolean;
}) {
    const [roleId, setRoleId] = useState(roles[0]?.id ?? 0);
    const role = roles.find((candidate) => candidate.id === roleId);
    const key = (module: Module, action: Action) => `${module}.${action}`;
    const [granted, setGranted] = useState<Set<string>>(
        () => new Set(role?.permissions.map((p) => key(p.module, p.action))),
    );
    const [saving, setSaving] = useState(false);

    if (!role) return <Empty title="No roles yet" />;

    const pick = (id: number) => {
        const next = roles.find((candidate) => candidate.id === id);
        setRoleId(id);
        setGranted(new Set(next?.permissions.map((p) => key(p.module, p.action))));
    };
    const toggle = (module: Module, action: Action, on: boolean) => {
        const next = new Set(granted);
        if (on) next.add(key(module, action));
        else next.delete(key(module, action));
        setGranted(next);
    };
    const locked = role.is_super_admin || !editable;
    const save = () =>
        router.put(
            `/roles/${role.id}/permissions`,
            {
                permissions: [...granted].map((entry) => {
                    const [module, action] = entry.split('.');
                    return { module, action };
                }),
            },
            { preserveScroll: true, onStart: () => setSaving(true), onFinish: () => setSaving(false) },
        );

    return (
        <div className="grid gap-6 lg:grid-cols-[240px_1fr]">
            <Panel title="Roles" flush>
                <ul>
                    {roles.map((candidate) => (
                        <li key={candidate.id}>
                            <button
                                type="button"
                                onClick={() => pick(candidate.id)}
                                className={`w-full border-b border-rule px-4 py-2.5 text-left text-sm last:border-b-0 hover:bg-sunken ${
                                    candidate.id === roleId ? 'bg-sunken font-medium' : ''
                                }`}
                            >
                                {candidate.name}
                            </button>
                        </li>
                    ))}
                </ul>
            </Panel>
            <Panel
                title={role.name}
                flush
                actions={
                    !locked && (
                        <Button variant="primary" size="sm" disabled={saving} onClick={save}>
                            Save permissions
                        </Button>
                    )
                }
            >
                {(role.description || role.is_super_admin) && (
                    <p className="border-b border-rule px-4 py-2.5 text-sm text-muted">
                        {role.is_super_admin ? 'Super admins can do everything in every unit.' : role.description}
                    </p>
                )}
                <Table>
                    <thead>
                        <tr>
                            <th>Module</th>
                            {actions.map((action) => (
                                <th key={action} className="text-center!">
                                    {humanize(action)}
                                </th>
                            ))}
                        </tr>
                    </thead>
                    <tbody>
                        {modules.map((module) => (
                            <tr key={module}>
                                <td>{moduleLabels[module] ?? humanize(module)}</td>
                                {actions.map((action) => (
                                    <td key={action} className="text-center">
                                        <Checkbox
                                            aria-label={`${humanize(action)} ${module}`}
                                            checked={role.is_super_admin || granted.has(key(module, action))}
                                            disabled={locked}
                                            onChange={(event) => toggle(module, action, event.target.checked)}
                                        />
                                    </td>
                                ))}
                            </tr>
                        ))}
                    </tbody>
                </Table>
            </Panel>
        </div>
    );
}
