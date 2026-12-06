import { Input, Select, formatLkr } from '@/components/ui';
import type { AccountOption, CostCentreOption } from '@/types/accounting';

import { AccountOptions, AddLineButton, CostCentreOptions, RemoveLineButton, replaceAt, toCents, toId } from './kit';

export interface JournalLineDraft {
    account_id: string;
    cost_centre_id: string;
    description: string;
    debit: string;
    credit: string;
}

export const blankJournalLine = (): JournalLineDraft => ({
    account_id: '',
    cost_centre_id: '',
    description: '',
    debit: '',
    credit: '',
});

export function journalLinesPayload(lines: JournalLineDraft[], withCostCentre = true) {
    return lines
        .filter((line) => line.account_id !== '')
        .map((line) => ({
            account_id: toId(line.account_id),
            debit_cents: toCents(line.debit),
            credit_cents: toCents(line.credit),
            ...(withCostCentre ? { cost_centre_id: toId(line.cost_centre_id) } : {}),
            description: line.description || null,
        }));
}

/** Debit and credit lines for a manual, recurring or opening journal, with running totals. */
export default function JournalLines({
    lines,
    onChange,
    accounts,
    centres,
    unit,
}: {
    lines: JournalLineDraft[];
    onChange: (lines: JournalLineDraft[]) => void;
    accounts: AccountOption[];
    centres?: CostCentreOption[];
    unit?: string;
}) {
    const debits = lines.reduce((sum, line) => sum + toCents(line.debit), 0);
    const credits = lines.reduce((sum, line) => sum + toCents(line.credit), 0);
    const difference = debits - credits;
    return (
        <div className="space-y-2">
            <div className="overflow-x-auto">
                <table className="w-full text-sm">
                    <thead className="text-left text-[12.5px] text-muted">
                        <tr>
                            <th className="w-64 pb-1 font-medium">Account</th>
                            {centres && <th className="w-44 pb-1 font-medium">Cost centre</th>}
                            <th className="pb-1 font-medium">Description</th>
                            <th className="w-32 pb-1 font-medium">Debit</th>
                            <th className="w-32 pb-1 font-medium">Credit</th>
                            <th className="w-10" />
                        </tr>
                    </thead>
                    <tbody>
                        {lines.map((line, index) => (
                            <tr key={index}>
                                <td className="py-1 pr-2">
                                    <Select
                                        value={line.account_id}
                                        onChange={(e) =>
                                            onChange(replaceAt(lines, index, { account_id: e.target.value }))
                                        }
                                    >
                                        <AccountOptions accounts={accounts} unit={unit} />
                                    </Select>
                                </td>
                                {centres && (
                                    <td className="py-1 pr-2">
                                        <Select
                                            value={line.cost_centre_id}
                                            onChange={(e) =>
                                                onChange(replaceAt(lines, index, { cost_centre_id: e.target.value }))
                                            }
                                        >
                                            <CostCentreOptions centres={centres} unit={unit} />
                                        </Select>
                                    </td>
                                )}
                                <td className="py-1 pr-2">
                                    <Input
                                        value={line.description}
                                        onChange={(e) =>
                                            onChange(replaceAt(lines, index, { description: e.target.value }))
                                        }
                                    />
                                </td>
                                <td className="py-1 pr-2">
                                    <Input
                                        inputMode="decimal"
                                        value={line.debit}
                                        placeholder="0.00"
                                        onChange={(e) =>
                                            onChange(
                                                replaceAt(lines, index, {
                                                    debit: e.target.value,
                                                    credit: e.target.value ? '' : line.credit,
                                                }),
                                            )
                                        }
                                    />
                                </td>
                                <td className="py-1 pr-2">
                                    <Input
                                        inputMode="decimal"
                                        value={line.credit}
                                        placeholder="0.00"
                                        onChange={(e) =>
                                            onChange(
                                                replaceAt(lines, index, {
                                                    credit: e.target.value,
                                                    debit: e.target.value ? '' : line.debit,
                                                }),
                                            )
                                        }
                                    />
                                </td>
                                <td className="py-1">
                                    <RemoveLineButton
                                        disabled={lines.length <= 2}
                                        onClick={() => onChange(lines.filter((_, at) => at !== index))}
                                    />
                                </td>
                            </tr>
                        ))}
                    </tbody>
                    <tfoot>
                        <tr className="text-sm">
                            <td colSpan={centres ? 3 : 2} className="pt-2 text-right text-muted">
                                Totals
                            </td>
                            <td className="num pt-2 pr-2 font-medium">{formatLkr(debits / 100)}</td>
                            <td className="num pt-2 pr-2 font-medium">{formatLkr(credits / 100)}</td>
                            <td />
                        </tr>
                    </tfoot>
                </table>
            </div>
            <div className="flex items-center justify-between">
                <AddLineButton onClick={() => onChange([...lines, blankJournalLine()])} />
                <span className={difference === 0 ? 'text-sm text-ok' : 'text-sm text-bad'}>
                    {difference === 0 ? 'Balanced' : `Out of balance by ${formatLkr(Math.abs(difference) / 100)}`}
                </span>
            </div>
        </div>
    );
}
