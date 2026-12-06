import { Link, router, useForm } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { useState } from 'react';

import { FieldGrid, FormErrors, toId } from '@/components/accounting/kit';
import {
    Badge,
    Button,
    Checkbox,
    Field,
    FilterBar,
    Input,
    Modal,
    PageHeader,
    Panel,
    Select,
    Table,
    Tabs,
    Textarea,
    humanize,
} from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Abilities, Account, AccountType, Unit } from '@/types/accounting';

const types: AccountType[] = ['asset', 'liability', 'equity', 'income', 'expense'];

export default function ChartOfAccounts({
    accounts,
    units,
    can,
}: {
    accounts: Account[];
    units: Unit[];
    can: Abilities;
}) {
    const [type, setType] = useState<AccountType | 'all'>('all');
    const [search, setSearch] = useState('');
    const [adding, setAdding] = useState(false);
    const shown = accounts.filter(
        (account) =>
            (type === 'all' || account.account_type === type) &&
            `${account.code} ${account.name}`.toLowerCase().includes(search.toLowerCase()),
    );
    const parent = (id: number | null) => accounts.find((account) => account.id === id);

    return (
        <AppLayout>
            <PageHeader
                title="Chart of accounts"
                description="One chart shared by both units. Accounts tied to a unit are only offered for that unit's entries."
                actions={
                    can.approve && (
                        <Button variant="primary" icon={<Plus size={16} />} onClick={() => setAdding(true)}>
                            Add account
                        </Button>
                    )
                }
            />
            <Tabs
                value={type}
                onChange={setType}
                items={[
                    { value: 'all' as const, label: 'All' },
                    ...types.map((value) => ({ value, label: `${humanize(value)}s` })),
                ]}
            />
            <Panel flush>
                <FilterBar count={`${shown.length} accounts`}>
                    <Input
                        className="max-w-xs"
                        placeholder="Search by code or name"
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                    />
                </FilterBar>
                <Table head={['Code', 'Account', 'Type', 'Unit', '']} empty="No accounts match.">
                    {shown.map((account) => (
                        <tr key={account.id}>
                            <td className="tabular-nums">{account.code}</td>
                            <td>
                                <Link
                                    href={`/accounting/accounts/${account.id}`}
                                    className="font-medium text-[var(--unit)] hover:underline"
                                >
                                    {account.name}
                                </Link>
                                {account.parent_id && (
                                    <div className="text-xs text-muted">Under {parent(account.parent_id)?.name}</div>
                                )}
                            </td>
                            <td>{humanize(account.account_type)}</td>
                            <td>
                                {account.business_unit_id
                                    ? units.find((unit) => unit.id === account.business_unit_id)?.name
                                    : 'Shared'}
                            </td>
                            <td className="text-right whitespace-nowrap">
                                {account.is_inter_unit && <Badge tone="info">Inter-unit</Badge>}{' '}
                                {!account.is_active && <Badge>Inactive</Badge>}{' '}
                                {can.approve && (
                                    <Button
                                        size="sm"
                                        variant="ghost"
                                        onClick={() =>
                                            router.patch(
                                                `/accounting/accounts/${account.id}`,
                                                { is_active: !account.is_active },
                                                { preserveScroll: true },
                                            )
                                        }
                                    >
                                        {account.is_active ? 'Deactivate' : 'Activate'}
                                    </Button>
                                )}
                            </td>
                        </tr>
                    ))}
                </Table>
            </Panel>
            <NewAccount open={adding} onClose={() => setAdding(false)} accounts={accounts} units={units} />
        </AppLayout>
    );
}

function NewAccount({
    open,
    onClose,
    accounts,
    units,
}: {
    open: boolean;
    onClose: () => void;
    accounts: Account[];
    units: Unit[];
}) {
    const form = useForm({
        code: '',
        name: '',
        account_type: 'expense',
        parent_id: '',
        business_unit_id: '',
        is_inter_unit: false,
        description: '',
    });
    const errors = form.errors as Record<string, string | undefined>;
    const submit = () => {
        form.transform((data) => ({
            ...data,
            parent_id: toId(data.parent_id),
            business_unit_id: toId(data.business_unit_id),
            description: data.description || null,
        }));
        form.post('/accounting/accounts', {
            onSuccess: () => {
                form.reset();
                onClose();
            },
        });
    };
    return (
        <Modal
            open={open}
            onClose={onClose}
            title="Add an account"
            footer={
                <>
                    <Button onClick={onClose}>Cancel</Button>
                    <Button variant="primary" disabled={form.processing} onClick={submit}>
                        Add account
                    </Button>
                </>
            }
        >
            <div className="space-y-4">
                <FormErrors
                    errors={errors}
                    fields={['code', 'name', 'account_type', 'parent_id', 'business_unit_id']}
                />
                <FieldGrid>
                    <Field label="Code" error={errors.code}>
                        <Input
                            value={form.data.code}
                            onChange={(e) => form.setData('code', e.target.value)}
                            placeholder="5410"
                        />
                    </Field>
                    <Field label="Type" error={errors.account_type}>
                        <Select
                            value={form.data.account_type}
                            onChange={(e) => form.setData('account_type', e.target.value)}
                        >
                            {types.map((value) => (
                                <option key={value} value={value}>
                                    {humanize(value)}
                                </option>
                            ))}
                        </Select>
                    </Field>
                </FieldGrid>
                <Field label="Name" error={errors.name}>
                    <Input value={form.data.name} onChange={(e) => form.setData('name', e.target.value)} />
                </Field>
                <FieldGrid>
                    <Field label="Parent account" error={errors.parent_id}>
                        <Select value={form.data.parent_id} onChange={(e) => form.setData('parent_id', e.target.value)}>
                            <option value="">None</option>
                            {accounts
                                .filter((account) => account.account_type === form.data.account_type)
                                .map((account) => (
                                    <option key={account.id} value={account.id}>
                                        {account.code} {account.name}
                                    </option>
                                ))}
                        </Select>
                    </Field>
                    <Field
                        label="Unit"
                        hint="Leave shared unless only one unit uses it."
                        error={errors.business_unit_id}
                    >
                        <Select
                            value={form.data.business_unit_id}
                            onChange={(e) => form.setData('business_unit_id', e.target.value)}
                        >
                            <option value="">Shared</option>
                            {units.map((unit) => (
                                <option key={unit.id} value={unit.id}>
                                    {unit.name}
                                </option>
                            ))}
                        </Select>
                    </Field>
                </FieldGrid>
                <Field label="Description">
                    <Textarea
                        value={form.data.description}
                        onChange={(e) => form.setData('description', e.target.value)}
                    />
                </Field>
                <Checkbox
                    label="Used for balances between the two units"
                    checked={form.data.is_inter_unit}
                    onChange={(e) => form.setData('is_inter_unit', e.target.checked)}
                />
            </div>
        </Modal>
    );
}
