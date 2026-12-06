import { router } from '@inertiajs/react';
import { useState } from 'react';

import { Button, Field, Input, Modal, Panel, Select, Table, Tabs, formatMoney } from '@/components/ui';
import PayrollLayout from '@/layouts/PayrollLayout';
import type { ApprovalChain, PayrollApprovalType, RoleOption } from '@/types/payroll';

interface Props {
    chains: ApprovalChain[];
    roles: RoleOption[];
}

// `amount` names what a threshold compares against; leave and attendance requests carry no amount.
const labels: Record<PayrollApprovalType, { title: string; amount: string | null }> = {
    payroll_run: { title: 'Payroll run', amount: 'net pay of the run' },
    salary_change: { title: 'Salary change', amount: 'new monthly pay' },
    loan_or_advance: { title: 'Loan or advance', amount: 'amount lent' },
    leave_request: { title: 'Leave request', amount: null },
    attendance_correction: { title: 'Attendance correction', amount: null },
};

const LEVELS = 3;

function names(roles: RoleOption[], ids: number[]): string {
    if (ids.length === 0) return 'Approved at once';
    return ids.map((id) => roles.find((role) => role.id === id)?.name ?? `Role ${id}`).join(' → ');
}

export default function ApprovalRules({ chains, roles }: Props) {
    const [editing, setEditing] = useState<ApprovalChain | null>(null);

    return (
        <PayrollLayout
            title="Payroll settings"
            description="Who approves payroll work. Each request goes to the roles in order; a larger amount can need more approvers."
        >
            <Tabs
                value="approvals"
                items={[{ value: 'approvals', label: 'Approval rules', href: '/payroll/settings/approval-rules' }]}
            />
            <Panel flush>
                <Table head={['Request', 'Approvers', 'Larger amounts', '']}>
                    {chains.map((chain) => (
                        <tr key={chain.transaction_type}>
                            <td className="font-medium">{labels[chain.transaction_type].title}</td>
                            <td>{names(roles, chain.roles)}</td>
                            <td className="text-muted">
                                {chain.threshold
                                    ? `From ${formatMoney(chain.threshold)}: ${names(roles, chain.above_roles)}`
                                    : '—'}
                            </td>
                            <td className="text-right">
                                <Button size="sm" onClick={() => setEditing(chain)}>
                                    Change
                                </Button>
                            </td>
                        </tr>
                    ))}
                </Table>
            </Panel>
            {editing && (
                <ChainForm
                    key={editing.transaction_type}
                    chain={editing}
                    roles={roles}
                    onClose={() => setEditing(null)}
                />
            )}
        </PayrollLayout>
    );
}

function padded(ids: number[]): string[] {
    return Array.from({ length: LEVELS }, (_, index) => (ids[index] ? String(ids[index]) : ''));
}

function chosen(levels: string[]): number[] {
    return levels.filter(Boolean).map(Number);
}

function ChainForm({ chain, roles, onClose }: { chain: ApprovalChain; roles: RoleOption[]; onClose: () => void }) {
    const [levels, setLevels] = useState(padded(chain.roles));
    const [larger, setLarger] = useState(chain.threshold !== null);
    const [threshold, setThreshold] = useState(chain.threshold ?? '');
    const [aboveLevels, setAboveLevels] = useState(padded(chain.above_roles));
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);
    const label = labels[chain.transaction_type];

    const save = () => {
        router.put(
            `/payroll/settings/approval-rules/${chain.transaction_type}`,
            {
                roles: chosen(levels),
                threshold: larger ? threshold : null,
                above_roles: larger ? chosen(aboveLevels) : [],
            },
            {
                preserveScroll: true,
                onStart: () => setProcessing(true),
                onFinish: () => setProcessing(false),
                onError: setErrors,
                onSuccess: onClose,
            },
        );
    };

    const levelSelects = (values: string[], set: (values: string[]) => void, prefix: string) =>
        values.map((value, index) => (
            <Field key={`${prefix}${index}`} label={`Level ${index + 1}`}>
                <Select
                    value={value}
                    onChange={(event) => set(values.map((v, i) => (i === index ? event.target.value : v)))}
                >
                    <option value="">{index === 0 ? 'No approval needed' : '—'}</option>
                    {roles.map((role) => (
                        <option key={role.id} value={role.id}>
                            {role.name}
                        </option>
                    ))}
                </Select>
            </Field>
        ));

    return (
        <Modal
            open
            title={`Approvers for ${label.title.toLowerCase()}`}
            onClose={onClose}
            footer={
                <>
                    <Button onClick={onClose}>Cancel</Button>
                    <Button variant="primary" disabled={processing} onClick={save}>
                        Save
                    </Button>
                </>
            }
        >
            <div className="grid gap-4">
                <div>
                    <p className="mb-2 text-sm text-muted">Every request goes to these roles, in order.</p>
                    <div className="grid gap-3 sm:grid-cols-3">{levelSelects(levels, setLevels, 'l')}</div>
                    {errors.roles && <p className="mt-1 text-[12px] text-bad">{errors.roles}</p>}
                </div>
                {label.amount && (
                    <label className="flex items-center gap-2 text-sm">
                        <input type="checkbox" checked={larger} onChange={(event) => setLarger(event.target.checked)} />
                        Larger amounts need different approvers
                    </label>
                )}
                {larger && label.amount && (
                    <div className="grid gap-3">
                        <Field label={`From this ${label.amount}`} error={errors.threshold}>
                            <Input
                                inputMode="decimal"
                                value={threshold}
                                onChange={(event) => setThreshold(event.target.value)}
                                placeholder="2000000"
                            />
                        </Field>
                        <div className="grid gap-3 sm:grid-cols-3">
                            {levelSelects(aboveLevels, setAboveLevels, 'a')}
                        </div>
                    </div>
                )}
                <p className="text-[12px] text-faint">Requests already waiting keep the approvers they started with.</p>
            </div>
        </Modal>
    );
}
