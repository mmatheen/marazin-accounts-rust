import { Form, Link } from '@inertiajs/react';

import { Button, Empty, FilterBar, Input, Panel, Select, Table, cx, humanize } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';

interface Entry {
    id: number;
    user_id: number | null;
    business_unit_id: number | null;
    action: string;
    auditable_type: string;
    auditable_id: number | null;
    before: unknown;
    after: unknown;
    ip_address: string | null;
    created_at: string;
}

interface Props {
    entries: {
        data: Entry[];
        total: number;
        links: { url: string | null; label: string; active: boolean }[];
    };
    people: { id: number; name: string }[];
    filters: { action: string | null; user_id: number | null; from: string | null; to: string | null };
}

const when = new Intl.DateTimeFormat('en-GB', {
    dateStyle: 'medium',
    timeStyle: 'short',
    timeZone: 'Asia/Colombo',
});

function describe(entry: Entry): string {
    const [subject, verb] = entry.action.split('.');
    const what = humanize(subject ?? entry.auditable_type);
    return verb ? `${what} ${verb.replaceAll('_', ' ')}` : what;
}

function decodeLabel(label: string): string {
    return label.replace('&laquo;', '«').replace('&raquo;', '»');
}

export default function AuditLogIndex({ entries, people, filters }: Props) {
    const personName = (id: number | null) =>
        id === null ? 'System' : (people.find((person) => person.id === id)?.name ?? `User ${id}`);
    const unitLabel = (entry: Entry) => (entry.business_unit_id === null ? '' : ` · unit ${entry.business_unit_id}`);

    return (
        <AppLayout
            title="Audit log"
            description="Every sign-in, approval and change to money, people and settings. Entries can't be edited or deleted."
        >
            <Panel flush>
                <Form action="/audit" method="get">
                    <FilterBar count={`${entries.total} entries`}>
                        <Input
                            name="action"
                            defaultValue={filters.action ?? ''}
                            placeholder="Action, e.g. payroll_run"
                            className="max-w-xs"
                        />
                        <Select name="user_id" defaultValue={filters.user_id ?? ''} className="w-auto">
                            <option value="">Everyone</option>
                            {people.map((person) => (
                                <option key={person.id} value={person.id}>
                                    {person.name}
                                </option>
                            ))}
                        </Select>
                        <Input name="from" type="date" defaultValue={filters.from ?? ''} className="w-auto" />
                        <Input name="to" type="date" defaultValue={filters.to ?? ''} className="w-auto" />
                        <Button type="submit" size="sm">
                            Filter
                        </Button>
                    </FilterBar>
                </Form>
                {entries.data.length === 0 ? (
                    <Empty title="No entries match">Clear the filters to see everything.</Empty>
                ) : (
                    <Table>
                        <thead>
                            <tr>
                                <th>When</th>
                                <th>Who</th>
                                <th>What</th>
                                <th>Record</th>
                                <th>Details</th>
                            </tr>
                        </thead>
                        <tbody>
                            {entries.data.map((entry) => (
                                <tr key={entry.id}>
                                    <td className="whitespace-nowrap text-muted">
                                        {when.format(new Date(entry.created_at))}
                                    </td>
                                    <td>
                                        {personName(entry.user_id)}
                                        {entry.ip_address && (
                                            <div className="text-[12px] text-faint">{entry.ip_address}</div>
                                        )}
                                    </td>
                                    <td>{describe(entry)}</td>
                                    <td className="whitespace-nowrap text-muted">
                                        {humanize(entry.auditable_type)} {entry.auditable_id ?? ''}
                                        {unitLabel(entry)}
                                    </td>
                                    <td>
                                        {(entry.before != null || entry.after != null) && (
                                            <details>
                                                <summary className="cursor-pointer text-[13px] text-[var(--unit)]">
                                                    Show change
                                                </summary>
                                                <pre className="mt-2 max-w-[48ch] overflow-x-auto rounded bg-sunken p-2 text-[12px]">
                                                    {JSON.stringify(
                                                        { before: entry.before, after: entry.after },
                                                        null,
                                                        2,
                                                    )}
                                                </pre>
                                            </details>
                                        )}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                )}
                {entries.links.length > 3 && (
                    <nav className="flex flex-wrap gap-1 border-t border-rule px-4 py-3" aria-label="Pages">
                        {entries.links.map((link, index) =>
                            link.url ? (
                                <Link
                                    key={index}
                                    href={link.url}
                                    preserveScroll
                                    className={cx(
                                        'rounded px-2.5 py-1 text-sm',
                                        link.active ? 'bg-[var(--unit)] text-white' : 'text-muted hover:bg-sunken',
                                    )}
                                >
                                    {decodeLabel(link.label)}
                                </Link>
                            ) : (
                                <span key={index} className="px-2.5 py-1 text-sm text-faint">
                                    {decodeLabel(link.label)}
                                </span>
                            ),
                        )}
                    </nav>
                )}
            </Panel>
        </AppLayout>
    );
}
