import type { ReactNode } from 'react';

import type { Person, Unit } from '@/types/payroll';

const money = new Intl.NumberFormat('en-LK', { minimumFractionDigits: 2, maximumFractionDigits: 2 });

export function formatMoney(value: string | number | null | undefined): string {
    const number = typeof value === 'string' ? Number(value) : (value ?? 0);
    return money.format(Number.isFinite(number) ? number : 0);
}

export function formatMonth(date: string): string {
    const [year, month] = date.split('-').map(Number);
    return new Date(Date.UTC(year, month - 1, 1)).toLocaleDateString('en-GB', {
        month: 'long',
        year: 'numeric',
        timeZone: 'UTC',
    });
}

export function humanize(value: string): string {
    const text = value.replaceAll('_', ' ');
    return text.charAt(0).toUpperCase() + text.slice(1);
}

export function personName(people: Person[], id: number | null | undefined): string {
    const person = people.find((p) => p.id === id);
    return person ? `${person.name} (${person.employee_no})` : `#${id ?? '?'}`;
}

export function unitCode(units: Unit[], id: number): string {
    return units.find((u) => u.id === id)?.code ?? `#${id}`;
}

export function Card({ title, actions, children }: { title?: string; actions?: ReactNode; children: ReactNode }) {
    return (
        <section className="rounded-lg border border-zinc-200 bg-white">
            {(title || actions) && (
                <header className="flex items-center justify-between gap-4 border-b border-zinc-200 px-4 py-3">
                    {title && <h2 className="text-sm font-semibold text-zinc-900">{title}</h2>}
                    {actions && <div className="flex items-center gap-2">{actions}</div>}
                </header>
            )}
            <div className="p-4">{children}</div>
        </section>
    );
}

export function Field({
    label,
    error,
    children,
    className = '',
}: {
    label: string;
    error?: string;
    children: ReactNode;
    className?: string;
}) {
    return (
        <label className={`block text-sm text-zinc-700 ${className}`}>
            <span className="mb-1 block">{label}</span>
            {children}
            {error && <span className="mt-1 block text-xs text-red-600">{error}</span>}
        </label>
    );
}

export const inputClass = 'w-full rounded border border-zinc-300 px-2 py-1.5 text-sm';
export const buttonClass =
    'rounded bg-zinc-900 px-3 py-1.5 text-sm font-medium text-white hover:bg-zinc-700 disabled:opacity-50';
export const secondaryButtonClass =
    'rounded border border-zinc-300 bg-white px-3 py-1.5 text-sm font-medium text-zinc-800 hover:bg-zinc-50 disabled:opacity-50';

export function PersonSelect({
    people,
    name = 'employee_id',
    optional = false,
}: {
    people: Person[];
    name?: string;
    optional?: boolean;
}) {
    return (
        <select name={name} className={inputClass} defaultValue="">
            <option value="" disabled={!optional}>
                {optional ? 'Nobody' : 'Choose a person'}
            </option>
            {people.map((person) => (
                <option key={person.id} value={person.id}>
                    {person.name} ({person.employee_no})
                </option>
            ))}
        </select>
    );
}

export function UnitSelect({ units, name = 'business_unit_id' }: { units: Unit[]; name?: string }) {
    return (
        <select name={name} className={inputClass} defaultValue={units[0]?.id}>
            {units.map((unit) => (
                <option key={unit.id} value={unit.id}>
                    {unit.code} · {unit.name}
                </option>
            ))}
        </select>
    );
}

const badgeColours: Record<string, string> = {
    approved: 'bg-emerald-50 text-emerald-700',
    locked: 'bg-emerald-50 text-emerald-700',
    pending: 'bg-amber-50 text-amber-700',
    pending_approval: 'bg-amber-50 text-amber-700',
    calculated: 'bg-sky-50 text-sky-700',
    rejected: 'bg-red-50 text-red-700',
    draft: 'bg-zinc-100 text-zinc-700',
};

export function Badge({ value }: { value: string }) {
    return (
        <span
            className={`rounded px-2 py-0.5 text-xs font-medium ${badgeColours[value] ?? 'bg-zinc-100 text-zinc-700'}`}
        >
            {humanize(value)}
        </span>
    );
}

export function Table({ head, children, empty }: { head: string[]; children: ReactNode; empty?: string }) {
    const hasRows = Array.isArray(children) ? children.length > 0 : Boolean(children);
    return (
        <div className="overflow-x-auto">
            <table className="w-full text-left text-sm">
                <thead className="border-b border-zinc-200 text-xs uppercase text-zinc-500">
                    <tr>
                        {head.map((cell) => (
                            <th key={cell} className="px-2 py-2 font-medium">
                                {cell}
                            </th>
                        ))}
                    </tr>
                </thead>
                <tbody className="divide-y divide-zinc-100">
                    {hasRows ? (
                        children
                    ) : (
                        <tr>
                            <td colSpan={head.length} className="px-2 py-6 text-center text-zinc-500">
                                {empty ?? 'Nothing here yet.'}
                            </td>
                        </tr>
                    )}
                </tbody>
            </table>
        </div>
    );
}

export function Cell({ children, right = false }: { children: ReactNode; right?: boolean }) {
    return <td className={`px-2 py-2 align-top ${right ? 'text-right tabular-nums' : ''}`}>{children}</td>;
}
