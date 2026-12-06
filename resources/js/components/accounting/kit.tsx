// Helpers shared by the sales, purchases, banking and accounting screens. Amounts travel as integer cents.

import { usePage } from '@inertiajs/react';
import { Plus, Trash2 } from 'lucide-react';
import type { ReactNode } from 'react';

import { Alert, Button, Money, Select, cx } from '@/components/ui';
import type { AccountOption, CostCentreOption, MoneyOption, Place, Unit } from '@/types/accounting';

/** An amount in cents shown as rupees. */
export function Cents({
    value,
    muted,
    className,
}: {
    value: number | null | undefined;
    muted?: boolean;
    className?: string;
}) {
    return <Money value={(value ?? 0) / 100} muted={muted} className={className} />;
}

/** Rupees typed in a form ("1,250.50") to integer cents. Blank or unreadable input is 0. */
export function toCents(value: string | number | null | undefined): number {
    const number = Number(String(value ?? '').replaceAll(',', ''));
    return Number.isFinite(number) ? Math.round(number * 100) : 0;
}

/** Cents as a plain rupee string for an input's starting value. */
export function toRupees(cents: number | null | undefined): string {
    return cents ? (cents / 100).toFixed(2) : '';
}

/** A select value ("" or "12") to an id, or null when nothing is picked. */
export function toId(value: string | number | null | undefined): number | null {
    if (value === '' || value === null || value === undefined) return null;
    const number = Number(value);
    return Number.isFinite(number) ? number : null;
}

export function nameOf<T extends { id: number; name: string }>(list: T[], id: number | null | undefined): string {
    if (id === null || id === undefined) return '—';
    return list.find((item) => item.id === id)?.name ?? `#${id}`;
}

export function accountLabel(accounts: AccountOption[], id: number | null | undefined): string {
    const account = accounts.find((item) => item.id === id);
    return account ? `${account.code} ${account.name}` : '—';
}

/** The unit picked in the sidebar, as a form's starting value; empty in the company view. */
export function useDefaultUnit(units: Unit[]): string {
    const { unit } = usePage().props;
    if (unit) return String(unit);
    return units.length === 1 ? String(units[0].id) : '';
}

/** Lists only the rows that belong to the unit picked in the sidebar (all rows in the company view). */
export function useUnitScope<T extends { business_unit_id: number | null }>(rows: T[]): T[] {
    const { unit } = usePage().props;
    return unit ? rows.filter((row) => row.business_unit_id === null || row.business_unit_id === unit) : rows;
}

export function UnitOptions({ units }: { units: Unit[] }) {
    return (
        <>
            <option value="">Choose a unit</option>
            {units.map((unit) => (
                <option key={unit.id} value={unit.id}>
                    {unit.name}
                </option>
            ))}
        </>
    );
}

export function LocationOptions({ locations, unit }: { locations: Place[]; unit?: string }) {
    const shown = locations.filter(
        (place) => !unit || place.business_unit_id === null || String(place.business_unit_id) === unit,
    );
    return (
        <>
            <option value="">Choose a location</option>
            {shown.map((place) => (
                <option key={place.id} value={place.id}>
                    {place.name}
                </option>
            ))}
        </>
    );
}

export function AccountOptions({
    accounts,
    types,
    unit,
    placeholder = 'Choose an account',
}: {
    accounts: AccountOption[];
    types?: AccountOption['account_type'][];
    unit?: string;
    placeholder?: string;
}) {
    const shown = accounts.filter(
        (account) =>
            (!types || types.includes(account.account_type)) &&
            (!unit || account.business_unit_id === null || String(account.business_unit_id) === unit),
    );
    return (
        <>
            <option value="">{placeholder}</option>
            {shown.map((account) => (
                <option key={account.id} value={account.id}>
                    {account.code} {account.name}
                </option>
            ))}
        </>
    );
}

export function CostCentreOptions({ centres, unit }: { centres: CostCentreOption[]; unit?: string }) {
    const shown = centres.filter((centre) => !unit || String(centre.business_unit_id) === unit);
    return (
        <>
            <option value="">No cost centre</option>
            {shown.map((centre) => (
                <option key={centre.id} value={centre.id}>
                    {centre.name}
                </option>
            ))}
        </>
    );
}

/** Bank accounts, petty cash boxes and cards; the value is the ledger account each one posts to. */
export function MoneySelect({
    money,
    unit,
    value,
    onChange,
    kinds,
    name,
}: {
    money: MoneyOption[];
    unit?: string;
    value?: string;
    onChange?: (value: string) => void;
    kinds?: MoneyOption['kind'][];
    name?: string;
}) {
    const shown = money.filter(
        (option) => (!unit || String(option.business_unit_id) === unit) && (!kinds || kinds.includes(option.kind)),
    );
    return (
        <Select name={name} value={value} onChange={onChange ? (event) => onChange(event.target.value) : undefined}>
            <option value="">Choose where the money is</option>
            {shown.map((option) => (
                <option key={option.id} value={option.account_id}>
                    {option.name}
                </option>
            ))}
        </Select>
    );
}

export const paymentMethods = [
    { value: 'bank_transfer', label: 'Bank transfer' },
    { value: 'cash', label: 'Cash' },
    { value: 'card', label: 'Card' },
    { value: 'cheque', label: 'Cheque' },
    { value: 'online', label: 'Online' },
];

/** Validation messages that don't sit under one field, such as those for a line (`lines.0.amount_cents`). */
export function FormErrors({ errors, fields = [] }: { errors: Record<string, string | undefined>; fields?: string[] }) {
    const messages = Object.entries(errors)
        .filter(([key, message]) => message && !fields.includes(key))
        .map(([, message]) => message as string);
    if (messages.length === 0) return null;
    return (
        <Alert tone="bad">
            {messages.length === 1 ? (
                messages[0]
            ) : (
                <ul className="list-disc pl-4">
                    {[...new Set(messages)].map((message) => (
                        <li key={message}>{message}</li>
                    ))}
                </ul>
            )}
        </Alert>
    );
}

/** A grid of form fields, two or three across on wide screens. */
export function FieldGrid({ children, columns = 2 }: { children: ReactNode; columns?: 2 | 3 | 4 }) {
    return (
        <div
            className={cx(
                'grid gap-4',
                columns === 2 && 'sm:grid-cols-2',
                columns === 3 && 'sm:grid-cols-3',
                columns === 4 && 'sm:grid-cols-2 lg:grid-cols-4',
            )}
        >
            {children}
        </div>
    );
}

/** The add and remove buttons around an editable list of lines. */
export function AddLineButton({ onClick, label = 'Add line' }: { onClick: () => void; label?: string }) {
    return (
        <Button size="sm" variant="ghost" icon={<Plus size={14} />} onClick={onClick}>
            {label}
        </Button>
    );
}

export function RemoveLineButton({ onClick, disabled }: { onClick: () => void; disabled?: boolean }) {
    return (
        <Button size="sm" variant="ghost" onClick={onClick} disabled={disabled} aria-label="Remove line">
            <Trash2 size={14} />
        </Button>
    );
}

/** Replaces one item of a list, for line editors. */
export function replaceAt<T>(list: T[], index: number, patch: Partial<T>): T[] {
    return list.map((item, at) => (at === index ? { ...item, ...patch } : item));
}

export function Pager({ page, last, href }: { page: number; last: number; href: (page: number) => string }) {
    if (last <= 1) return null;
    return (
        <div className="flex items-center justify-end gap-3 border-t border-rule px-4 py-3 text-[13px] text-muted">
            <span>
                Page {page} of {last}
            </span>
            {page > 1 && (
                <a className="text-[var(--unit)] hover:underline" href={href(page - 1)}>
                    Previous
                </a>
            )}
            {page < last && (
                <a className="text-[var(--unit)] hover:underline" href={href(page + 1)}>
                    Next
                </a>
            )}
        </div>
    );
}
