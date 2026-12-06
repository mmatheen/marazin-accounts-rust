// Interim building blocks for the Academy screens, named and shaped after the shared components the UI reference
// (docs/UI-REFERENCE.md) puts in `@/components/ui`. They use only the reference's theme tokens; once the shared
// components land, the pages switch their imports and this file goes.
import { Link } from '@inertiajs/react';
import type { ButtonHTMLAttributes, InputHTMLAttributes, ReactNode, SelectHTMLAttributes } from 'react';
import { useEffect, useRef, useState } from 'react';

const money = new Intl.NumberFormat('en-LK', { minimumFractionDigits: 2, maximumFractionDigits: 2 });

export function formatCents(cents: number | null | undefined): string {
    return money.format((cents ?? 0) / 100);
}

export function humanize(value: string): string {
    const text = value.replaceAll('_', ' ');
    return text.charAt(0).toUpperCase() + text.slice(1);
}

export function formatDate(date: string | null | undefined): string {
    if (!date) return '—';
    const [year, month, day] = date.slice(0, 10).split('-').map(Number);
    return new Date(Date.UTC(year, month - 1, day)).toLocaleDateString('en-GB', {
        day: 'numeric',
        month: 'short',
        year: 'numeric',
        timeZone: 'UTC',
    });
}

export function Money({ cents, mutedZero = false }: { cents: number | null | undefined; mutedZero?: boolean }) {
    return <span className={mutedZero && !cents ? 'text-faint' : undefined}>{formatCents(cents)}</span>;
}

export function PageHeader({
    title,
    description,
    actions,
    back,
    badge,
}: {
    title: string;
    description?: string;
    actions?: ReactNode;
    back?: { href: string; label: string };
    badge?: ReactNode;
}) {
    return (
        <header className="mb-6 space-y-2">
            {back && (
                <Link href={back.href} className="text-sm text-muted hover:text-ink">
                    ← {back.label}
                </Link>
            )}
            <div className="flex flex-wrap items-start justify-between gap-4">
                <div>
                    <div className="flex items-center gap-3">
                        <h1 className="text-[22px] font-semibold text-ink">{title}</h1>
                        {badge}
                    </div>
                    {description && <p className="mt-1 text-sm text-muted">{description}</p>}
                </div>
                {actions && <div className="flex flex-wrap items-center gap-2">{actions}</div>}
            </div>
        </header>
    );
}

export function Panel({
    title,
    actions,
    flush = false,
    children,
}: {
    title?: string;
    actions?: ReactNode;
    flush?: boolean;
    children: ReactNode;
}) {
    return (
        <section className="rounded-lg border border-rule bg-surface">
            {(title || actions) && (
                <header className="flex items-center justify-between gap-4 border-b border-rule px-4 py-3">
                    {title && <h2 className="text-sm font-semibold text-ink">{title}</h2>}
                    {actions && <div className="flex items-center gap-2">{actions}</div>}
                </header>
            )}
            <div className={flush ? '' : 'p-4'}>{children}</div>
        </section>
    );
}

export function FilterBar({ children, count }: { children?: ReactNode; count?: string }) {
    return (
        <div className="flex flex-wrap items-end gap-3 border-b border-rule px-4 py-3">
            {children}
            {count && <span className="ml-auto text-sm text-muted">{count}</span>}
        </div>
    );
}

export function Table({
    head,
    children,
}: {
    head: (string | { label: string; num?: boolean })[];
    children: ReactNode;
}) {
    return (
        <div className="overflow-x-auto">
            <table className="w-full text-left text-sm">
                <thead className="bg-sunken text-[12.5px] text-muted">
                    <tr>
                        {head.map((cell, index) => {
                            const { label, num } = typeof cell === 'string' ? { label: cell, num: false } : cell;
                            return (
                                <th key={index} className={`px-4 py-2 font-medium ${num ? 'num text-right' : ''}`}>
                                    {label}
                                </th>
                            );
                        })}
                    </tr>
                </thead>
                <tbody className="divide-y divide-rule">{children}</tbody>
            </table>
        </div>
    );
}

export function Row({ children }: { children: ReactNode }) {
    return <tr className="hover:bg-sunken">{children}</tr>;
}

export function Cell({ children, num = false }: { children?: ReactNode; num?: boolean }) {
    return (
        <td className={`px-4 py-2 align-top ${num ? 'num text-right whitespace-nowrap tabular-nums' : ''}`}>
            {children}
        </td>
    );
}

/// The first column of a list: the record's name as a link with a muted sub-line.
export function NameCell({ href, name, sub }: { href: string; name: string; sub?: string }) {
    return (
        <td className="px-4 py-2 align-top">
            <Link href={href} className="font-medium text-(--unit) hover:underline">
                {name}
            </Link>
            {sub && <div className="text-xs text-muted">{sub}</div>}
        </td>
    );
}

export function Empty({ title, hint, action }: { title: string; hint?: string; action?: ReactNode }) {
    return (
        <div className="px-4 py-10 text-center">
            <p className="font-medium text-ink">{title}</p>
            {hint && <p className="mt-1 text-sm text-muted">{hint}</p>}
            {action && <div className="mt-4">{action}</div>}
        </div>
    );
}

type Variant = 'primary' | 'secondary' | 'ghost' | 'danger';

const variants: Record<Variant, string> = {
    primary: 'bg-(--unit) text-white hover:opacity-90',
    secondary: 'border border-rule-strong bg-surface text-ink hover:bg-sunken',
    ghost: 'text-muted hover:bg-sunken hover:text-ink',
    danger: 'bg-bad text-white hover:opacity-90',
};

export function Button({
    variant = 'secondary',
    size = 'md',
    className = '',
    ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & { variant?: Variant; size?: 'sm' | 'md' }) {
    const sizing = size === 'sm' ? 'h-8 px-2.5 text-xs' : 'h-9 px-3 text-sm';
    return (
        <button
            type="button"
            {...props}
            className={`inline-flex items-center gap-1.5 rounded-md font-medium disabled:opacity-50 ${sizing} ${variants[variant]} ${className}`}
        />
    );
}

type Tone = 'neutral' | 'ok' | 'warn' | 'bad' | 'info';

const tones: Record<Tone, string> = {
    neutral: 'bg-sunken text-muted',
    ok: 'bg-ok-soft text-ok',
    warn: 'bg-warn-soft text-warn',
    bad: 'bg-bad-soft text-bad',
    info: 'bg-info-soft text-info',
};

export function Badge({ tone = 'neutral', children }: { tone?: Tone; children: ReactNode }) {
    return (
        <span className={`rounded px-2 py-0.5 text-xs font-medium whitespace-nowrap ${tones[tone]}`}>{children}</span>
    );
}

const statusTones: Record<string, [Tone, string]> = {
    pending: ['warn', 'Awaiting approval'],
    approved: ['ok', 'Approved'],
    rejected: ['bad', 'Rejected'],
    cancelled: ['neutral', 'Cancelled'],
    active: ['ok', 'Active'],
    dropped: ['bad', 'Dropped out'],
    transferred: ['info', 'Transferred'],
    completed: ['neutral', 'Completed'],
    scheduled: ['neutral', 'Scheduled'],
    due: ['warn', 'Due'],
    paid: ['ok', 'Paid'],
    uncollectable: ['bad', 'Uncollectable'],
    with_admin: ['warn', 'With admin'],
    handed_over: ['info', 'Handed over'],
    deposited: ['ok', 'Deposited'],
};

export function StatusBadge({ status }: { status: string }) {
    const [tone, label] = statusTones[status] ?? ['neutral', humanize(status)];
    return <Badge tone={tone}>{label}</Badge>;
}

export function Field({
    label,
    hint,
    error,
    children,
    className = '',
}: {
    label: string;
    hint?: string;
    error?: string;
    children: ReactNode;
    className?: string;
}) {
    return (
        <label className={`block text-sm ${className}`}>
            <span className="mb-1 block font-medium text-ink">{label}</span>
            {children}
            {hint && !error && <span className="mt-1 block text-xs text-faint">{hint}</span>}
            {error && <span className="mt-1 block text-xs text-bad">{error}</span>}
        </label>
    );
}

const control =
    'h-9 w-full rounded-md border border-rule-strong bg-surface px-2.5 text-sm text-ink focus:outline-2 focus:outline-(--unit)';

export function Input(props: InputHTMLAttributes<HTMLInputElement>) {
    return <input {...props} className={`${control} ${props.className ?? ''}`} />;
}

export function Select({ children, ...props }: SelectHTMLAttributes<HTMLSelectElement>) {
    return (
        <select {...props} className={`${control} ${props.className ?? ''}`}>
            {children}
        </select>
    );
}

export function Textarea(props: InputHTMLAttributes<HTMLTextAreaElement>) {
    return <textarea {...props} className={`${control} h-20 py-1.5 ${props.className ?? ''}`} />;
}

export function Tabs<T extends string>({
    tabs,
    current,
    onChange,
}: {
    tabs: { id: T; label: string; count?: number }[];
    current: T;
    onChange: (id: T) => void;
}) {
    return (
        <div role="tablist" className="mb-4 flex gap-4 border-b border-rule">
            {tabs.map((tab) => (
                <button
                    key={tab.id}
                    type="button"
                    role="tab"
                    aria-selected={tab.id === current}
                    onClick={() => onChange(tab.id)}
                    className={`-mb-px border-b-2 px-1 py-2 text-sm ${
                        tab.id === current
                            ? 'border-(--unit) font-medium text-ink'
                            : 'border-transparent text-muted hover:text-ink'
                    }`}
                >
                    {tab.label}
                    {tab.count !== undefined && <span className="ml-1.5 text-xs text-faint">{tab.count}</span>}
                </button>
            ))}
        </div>
    );
}

/// The selected tab, kept in the URL hash so a reload or a redirect back lands on the same tab.
export function useTab<T extends string>(tabs: readonly T[], fallback: T): [T, (tab: T) => void] {
    const read = () => {
        const hash = typeof window === 'undefined' ? '' : window.location.hash.slice(1);
        return (tabs as readonly string[]).includes(hash) ? (hash as T) : fallback;
    };
    const [tab, setTab] = useState<T>(fallback);
    useEffect(() => setTab(read()), []); // eslint-disable-line react-hooks/exhaustive-deps
    return [
        tab,
        (next: T) => {
            window.history.replaceState(window.history.state, '', `#${next}`);
            setTab(next);
        },
    ];
}

export function Figure({ label, value, sub }: { label: string; value: ReactNode; sub?: string }) {
    return (
        <div>
            <div className="text-sm text-muted">{label}</div>
            <div className="num text-[22px] font-semibold text-ink tabular-nums">{value}</div>
            {sub && <div className="text-xs text-faint">{sub}</div>}
        </div>
    );
}

export function Figures({ children }: { children: ReactNode }) {
    return (
        <div className="grid grid-cols-2 gap-6 rounded-lg border border-rule bg-surface p-4 md:grid-cols-4">
            {children}
        </div>
    );
}

/// A native dialog for create and edit forms opened from a list screen.
export function Modal({
    open,
    onClose,
    title,
    children,
}: {
    open: boolean;
    onClose: () => void;
    title: string;
    children: ReactNode;
}) {
    const dialog = useRef<HTMLDialogElement>(null);

    useEffect(() => {
        if (open && !dialog.current?.open) dialog.current?.showModal();
        if (!open && dialog.current?.open) dialog.current.close();
    }, [open]);

    return (
        <dialog
            ref={dialog}
            onClose={onClose}
            className="m-auto w-full max-w-2xl rounded-lg border border-rule bg-surface p-0 text-ink backdrop:bg-black/40"
        >
            <header className="flex items-center justify-between border-b border-rule px-5 py-3">
                <h2 className="font-semibold">{title}</h2>
                <button type="button" onClick={onClose} aria-label="Close" className="text-muted hover:text-ink">
                    ✕
                </button>
            </header>
            <div className="max-h-[75vh] overflow-y-auto px-5 py-4">{open && children}</div>
        </dialog>
    );
}

export function ModalFooter({ children }: { children: ReactNode }) {
    return <div className="mt-5 flex justify-end gap-2">{children}</div>;
}
