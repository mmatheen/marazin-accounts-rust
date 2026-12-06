import { Input, Select, formatLkr } from '@/components/ui';
import type { AccountOption } from '@/types/accounting';

import { AccountOptions, AddLineButton, RemoveLineButton, replaceAt, toCents, toId } from './kit';

export interface SalesLine {
    description: string;
    quantity: string;
    unit_price: string;
    account_id: string;
}

export const blankSalesLine = (): SalesLine => ({ description: '', quantity: '1', unit_price: '', account_id: '' });

/** Lines as the invoice, quotation and recurring invoice handlers expect them. */
export function salesLinesPayload(lines: SalesLine[], withAccount = true) {
    return lines
        .filter((line) => line.description.trim() !== '')
        .map((line) => ({
            description: line.description,
            quantity: line.quantity || '1',
            unit_price_cents: toCents(line.unit_price),
            ...(withAccount ? { account_id: toId(line.account_id) } : {}),
        }));
}

export function salesLinesTotal(lines: SalesLine[]): number {
    return lines.reduce((sum, line) => sum + Number(line.quantity || 0) * toCents(line.unit_price), 0);
}

/** An editable table of invoice-style lines: description, quantity, unit price and an optional income account. */
export default function SalesLines({
    lines,
    onChange,
    accounts,
    unit,
    withAccount = true,
}: {
    lines: SalesLine[];
    onChange: (lines: SalesLine[]) => void;
    accounts?: AccountOption[];
    unit?: string;
    withAccount?: boolean;
}) {
    const total = salesLinesTotal(lines);
    return (
        <div className="space-y-2">
            <div className="overflow-x-auto">
                <table className="w-full text-sm">
                    <thead className="text-left text-[12.5px] text-muted">
                        <tr>
                            <th className="pb-1 font-medium">Description</th>
                            <th className="w-20 pb-1 font-medium">Qty</th>
                            <th className="w-32 pb-1 font-medium">Unit price</th>
                            {withAccount && accounts && <th className="w-52 pb-1 font-medium">Income account</th>}
                            <th className="w-28 pb-1 text-right font-medium">Amount</th>
                            <th className="w-10" />
                        </tr>
                    </thead>
                    <tbody>
                        {lines.map((line, index) => (
                            <tr key={index} className="align-top">
                                <td className="py-1 pr-2">
                                    <Input
                                        value={line.description}
                                        onChange={(e) =>
                                            onChange(replaceAt(lines, index, { description: e.target.value }))
                                        }
                                        placeholder="What was sold"
                                    />
                                </td>
                                <td className="py-1 pr-2">
                                    <Input
                                        inputMode="decimal"
                                        value={line.quantity}
                                        onChange={(e) =>
                                            onChange(replaceAt(lines, index, { quantity: e.target.value }))
                                        }
                                    />
                                </td>
                                <td className="py-1 pr-2">
                                    <Input
                                        inputMode="decimal"
                                        value={line.unit_price}
                                        onChange={(e) =>
                                            onChange(replaceAt(lines, index, { unit_price: e.target.value }))
                                        }
                                        placeholder="0.00"
                                    />
                                </td>
                                {withAccount && accounts && (
                                    <td className="py-1 pr-2">
                                        <Select
                                            value={line.account_id}
                                            onChange={(e) =>
                                                onChange(replaceAt(lines, index, { account_id: e.target.value }))
                                            }
                                        >
                                            <AccountOptions
                                                accounts={accounts}
                                                types={['income']}
                                                unit={unit}
                                                placeholder="By invoice type"
                                            />
                                        </Select>
                                    </td>
                                )}
                                <td className="num py-2 pr-2">
                                    {formatLkr((Number(line.quantity || 0) * toCents(line.unit_price)) / 100)}
                                </td>
                                <td className="py-1">
                                    <RemoveLineButton
                                        disabled={lines.length === 1}
                                        onClick={() => onChange(lines.filter((_, at) => at !== index))}
                                    />
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
            <div className="flex items-center justify-between">
                <AddLineButton onClick={() => onChange([...lines, blankSalesLine()])} />
                <span className="text-sm text-muted">
                    Subtotal <span className="ml-2 font-medium text-ink tabular-nums">{formatLkr(total / 100)}</span>
                </span>
            </div>
        </div>
    );
}
