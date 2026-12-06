// Academy helpers on top of the shared components in `@/components/ui`: money in whole cents, the Academy's status
// words, list cells with right-aligned number columns, and tabs that remember themselves in the URL.
import { Link } from '@inertiajs/react';
import { useEffect, useState, type ReactNode } from 'react';

import {
    Empty as SharedEmpty,
    FigureStrip,
    Money as SharedMoney,
    PageHeader as SharedPageHeader,
    Table as SharedTable,
    Tabs as SharedTabs,
    formatLkr,
    humanize,
    type Tone,
    Badge,
} from '@/components/ui';

export {
    Badge,
    Button,
    Field,
    Figure,
    FilterBar,
    Input,
    Modal,
    Panel,
    Select,
    Textarea,
    humanize,
} from '@/components/ui';

export function formatCents(cents: number | null | undefined): string {
    return formatLkr((cents ?? 0) / 100);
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
    return <SharedMoney value={(cents ?? 0) / 100} muted={mutedZero} />;
}

export function PageHeader({
    title,
    badge,
    ...props
}: {
    title: string;
    badge?: ReactNode;
    description?: string;
    actions?: ReactNode;
    back?: { href: string; label: string };
}) {
    return (
        <SharedPageHeader
            {...props}
            title={
                badge ? (
                    <span className="flex flex-wrap items-center gap-3">
                        {title}
                        {badge}
                    </span>
                ) : (
                    title
                )
            }
        />
    );
}

export function Empty({ title, hint, action }: { title: string; hint?: string; action?: ReactNode }) {
    return (
        <SharedEmpty title={title} action={action}>
            {hint}
        </SharedEmpty>
    );
}

export const Figures = FigureStrip;

/// A table whose head may mark number columns, which are right-aligned.
export function Table({
    head,
    children,
}: {
    head: (string | { label: string; num?: boolean })[];
    children: ReactNode;
}) {
    return (
        <SharedTable>
            <thead>
                <tr>
                    {head.map((cell, index) => {
                        const { label, num } = typeof cell === 'string' ? { label: cell, num: false } : cell;
                        return (
                            <th key={index} className={num ? 'num' : undefined}>
                                {label}
                            </th>
                        );
                    })}
                </tr>
            </thead>
            <tbody>{children}</tbody>
        </SharedTable>
    );
}

export function Row({ children }: { children: ReactNode }) {
    return <tr>{children}</tr>;
}

export function Cell({ children, num = false }: { children?: ReactNode; num?: boolean }) {
    return <td className={num ? 'num' : undefined}>{children}</td>;
}

/// The first column of a list: the record's name as a link in the unit colour with a muted sub-line.
export function NameCell({ href, name, sub }: { href: string; name: string; sub?: string }) {
    return (
        <td>
            <Link href={href} className="font-medium text-[var(--unit)] hover:underline">
                {name}
            </Link>
            {sub && <div className="text-xs text-muted">{sub}</div>}
        </td>
    );
}

const statuses: Record<string, [Tone, string]> = {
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
    const [tone, label] = statuses[status] ?? ['neutral', humanize(status)];
    return <Badge tone={tone}>{label}</Badge>;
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
        <SharedTabs
            value={current}
            onChange={onChange}
            items={tabs.map((tab) => ({
                value: tab.id,
                label: (
                    <>
                        {tab.label}
                        {tab.count !== undefined && <span className="ml-1.5 text-xs text-faint">{tab.count}</span>}
                    </>
                ),
            }))}
        />
    );
}

/// The selected tab, kept in the URL hash so a reload or a redirect back lands on the same tab.
export function useTab<T extends string>(tabs: readonly T[], fallback: T): [T, (tab: T) => void] {
    const [tab, setTab] = useState<T>(fallback);

    useEffect(() => {
        const hash = window.location.hash.slice(1);
        if ((tabs as readonly string[]).includes(hash)) setTab(hash as T);
    }, [tabs]);

    return [
        tab,
        (next: T) => {
            window.history.replaceState(window.history.state, '', `#${next}`);
            setTab(next);
        },
    ];
}

export function ModalFooter({ children }: { children: ReactNode }) {
    return <div className="mt-5 flex justify-end gap-2">{children}</div>;
}

export function plural(count: number, one: string, many = `${one}s`): string {
    return `${count} ${count === 1 ? one : many}`;
}
