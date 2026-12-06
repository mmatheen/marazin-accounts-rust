import { Cell, Table, formatMoney, formatMonth } from '@/components/ui';
import { metricLabel, metrics } from '@/types/management';
import type { Variance } from '@/types/management';

const isMoney = (metric: Variance['metric']) => metrics.find((m) => m.value === metric)?.money ?? true;

function amount(line: Variance, value: string | null) {
    if (value === null) return '—';
    return isMoney(line.metric) ? formatMoney(value) : Number(value).toLocaleString('en-GB');
}

// Budget against actual per month and metric. Favourable variances are green, unfavourable red; months with no
// figures yet show the budget alone.
export default function BudgetVariance({ lines }: { lines: Variance[] }) {
    return (
        <Table
            head={['Month', 'Measure', 'Budget', 'Actual', 'Variance', 'Variance %']}
            empty="This budget has no lines yet."
        >
            {lines.map((line) => {
                const tone = line.favourable === null ? '' : line.favourable ? 'text-ok' : 'text-bad';
                return (
                    <tr key={`${line.period}-${line.metric}`}>
                        <Cell>{formatMonth(line.period)}</Cell>
                        <Cell>{metricLabel(line.metric)}</Cell>
                        <Cell right>{amount(line, line.budget)}</Cell>
                        <Cell right>{amount(line, line.actual)}</Cell>
                        <Cell right>
                            <span className={tone}>{amount(line, line.variance)}</span>
                        </Cell>
                        <Cell right>
                            <span className={tone}>
                                {line.variance_percent === null ? '—' : `${Number(line.variance_percent).toFixed(1)}%`}
                            </span>
                        </Cell>
                    </tr>
                );
            })}
        </Table>
    );
}
