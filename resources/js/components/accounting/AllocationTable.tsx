import { Input, formatLkr } from '@/components/ui';

import { Cents, toCents } from './kit';

export interface OpenDocument {
    id: number;
    number: string | null;
    date: string;
    due_on: string;
    outstanding_cents: number;
}

/** Spreads an amount over open documents, oldest due first. */
export function allocateOldestFirst(documents: OpenDocument[], amountCents: number): Record<number, string> {
    let left = amountCents;
    const result: Record<number, string> = {};
    for (const document of [...documents].sort((a, b) => a.due_on.localeCompare(b.due_on))) {
        const take = Math.max(0, Math.min(left, document.outstanding_cents));
        result[document.id] = take > 0 ? (take / 100).toFixed(2) : '';
        left -= take;
    }
    return result;
}

/** Inputs for how much of a payment goes to each open invoice or bill. */
export default function AllocationTable({
    documents,
    values,
    onChange,
    empty,
}: {
    documents: OpenDocument[];
    values: Record<number, string>;
    onChange: (values: Record<number, string>) => void;
    empty: string;
}) {
    if (documents.length === 0) return <p className="text-sm text-muted">{empty}</p>;
    const allocated = Object.values(values).reduce((sum, value) => sum + toCents(value), 0);
    return (
        <div className="overflow-x-auto">
            <table className="w-full text-sm">
                <thead className="text-left text-[12.5px] text-muted">
                    <tr>
                        <th className="pb-1 font-medium">Number</th>
                        <th className="pb-1 font-medium">Date</th>
                        <th className="pb-1 font-medium">Due</th>
                        <th className="pb-1 text-right font-medium">Outstanding</th>
                        <th className="w-36 pb-1 pl-3 font-medium">Pay now</th>
                    </tr>
                </thead>
                <tbody>
                    {documents.map((document) => (
                        <tr key={document.id}>
                            <td className="py-1">{document.number ?? `#${document.id}`}</td>
                            <td className="py-1">{document.date}</td>
                            <td className="py-1">{document.due_on}</td>
                            <td className="num py-1">
                                <Cents value={document.outstanding_cents} />
                            </td>
                            <td className="py-1 pl-3">
                                <Input
                                    inputMode="decimal"
                                    value={values[document.id] ?? ''}
                                    onChange={(e) => onChange({ ...values, [document.id]: e.target.value })}
                                    placeholder="0.00"
                                />
                            </td>
                        </tr>
                    ))}
                </tbody>
                <tfoot>
                    <tr>
                        <td colSpan={4} className="pt-2 text-right text-muted">
                            Allocated
                        </td>
                        <td className="num pt-2 pl-3 font-medium">{formatLkr(allocated / 100)}</td>
                    </tr>
                </tfoot>
            </table>
        </div>
    );
}
