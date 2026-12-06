import { useForm } from '@inertiajs/react';

import { Button, Checkbox, Field, Input, Modal, Select, Textarea } from '@/components/ui';
import type { Unit } from '@/types/accounting';

import { FieldGrid, UnitOptions, useDefaultUnit } from './kit';

export interface PartyValues {
    name: string;
    email: string | null;
    phone: string | null;
    address: string | null;
    credit_days: number;
    is_active?: boolean;
    business_unit_id?: number;
    currency?: string;
}

/** Add or edit a client or vendor. Clients belong to a unit; vendors are shared and have a currency. */
export default function PartyForm({
    open,
    onClose,
    kind,
    action,
    method,
    party,
    units = [],
}: {
    open: boolean;
    onClose: () => void;
    kind: 'client' | 'vendor';
    action: string;
    method: 'post' | 'patch';
    party?: PartyValues;
    units?: Unit[];
}) {
    const defaultUnit = useDefaultUnit(units);
    const form = useForm({
        business_unit_id: party?.business_unit_id ? String(party.business_unit_id) : defaultUnit,
        name: party?.name ?? '',
        email: party?.email ?? '',
        phone: party?.phone ?? '',
        address: party?.address ?? '',
        credit_days: String(party?.credit_days ?? 30),
        currency: party?.currency ?? 'LKR',
        is_active: party?.is_active ?? true,
    });
    const errors = form.errors as Record<string, string | undefined>;
    const submit = () => {
        form.transform((data) => ({
            ...(kind === 'client' && method === 'post' ? { business_unit_id: data.business_unit_id } : {}),
            ...(kind === 'vendor' && method === 'post' ? { currency: data.currency } : {}),
            ...(method === 'patch' ? { is_active: data.is_active } : {}),
            name: data.name,
            email: data.email,
            phone: data.phone,
            address: data.address,
            credit_days: Number(data.credit_days || 0),
        }));
        form.submit(method, action, {
            onSuccess: () => {
                if (method === 'post') form.reset();
                onClose();
            },
        });
    };
    const noun = kind === 'client' ? 'client' : 'vendor';

    return (
        <Modal
            open={open}
            onClose={onClose}
            title={method === 'post' ? `Add ${noun}` : `Edit ${noun}`}
            footer={
                <>
                    <Button onClick={onClose}>Cancel</Button>
                    <Button variant="primary" disabled={form.processing} onClick={submit}>
                        {method === 'post' ? `Add ${noun}` : 'Save changes'}
                    </Button>
                </>
            }
        >
            <div className="space-y-4">
                {kind === 'client' && method === 'post' && (
                    <Field label="Unit" error={errors.business_unit_id}>
                        <Select
                            value={form.data.business_unit_id}
                            onChange={(e) => form.setData('business_unit_id', e.target.value)}
                        >
                            <UnitOptions units={units} />
                        </Select>
                    </Field>
                )}
                <Field label="Name" error={errors.name}>
                    <Input value={form.data.name} onChange={(e) => form.setData('name', e.target.value)} />
                </Field>
                <FieldGrid>
                    <Field label="Email" error={errors.email}>
                        <Input
                            type="email"
                            value={form.data.email}
                            onChange={(e) => form.setData('email', e.target.value)}
                        />
                    </Field>
                    <Field label="Phone" error={errors.phone}>
                        <Input value={form.data.phone} onChange={(e) => form.setData('phone', e.target.value)} />
                    </Field>
                    <Field
                        label="Credit days"
                        hint="Days until an invoice or bill falls due."
                        error={errors.credit_days}
                    >
                        <Input
                            inputMode="numeric"
                            value={form.data.credit_days}
                            onChange={(e) => form.setData('credit_days', e.target.value)}
                        />
                    </Field>
                    {kind === 'vendor' && method === 'post' && (
                        <Field label="Currency" error={errors.currency}>
                            <Input
                                value={form.data.currency}
                                maxLength={3}
                                onChange={(e) => form.setData('currency', e.target.value.toUpperCase())}
                            />
                        </Field>
                    )}
                </FieldGrid>
                <Field label="Address" error={errors.address}>
                    <Textarea value={form.data.address} onChange={(e) => form.setData('address', e.target.value)} />
                </Field>
                {method === 'patch' && (
                    <Checkbox
                        label="Active"
                        checked={form.data.is_active}
                        onChange={(e) => form.setData('is_active', e.target.checked)}
                    />
                )}
            </div>
        </Modal>
    );
}
