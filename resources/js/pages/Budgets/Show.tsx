import { Link } from '@inertiajs/react';

import BudgetVariance from '@/components/management/BudgetVariance';
import { Card, formatMonth, humanize, secondaryButtonClass } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Budget, Variance } from '@/types/management';
import type { Unit } from '@/types/payroll';

interface Props {
    budget: Budget & { lines: Variance[] };
    units: Unit[];
}

export default function BudgetShow({ budget, units }: Props) {
    const unit = units.find((u) => u.id === budget.business_unit_id);

    return (
        <AppLayout title={budget.name}>
            <Link href="/accounting/budgets" className="text-sm text-muted underline">
                Back to budgets
            </Link>
            <p className="text-sm text-muted">
                {unit ? `${unit.code} · ${unit.name}` : ''} · {humanize(budget.scope_type)}: {budget.scope_name} · from{' '}
                {formatMonth(budget.starts_on)}. Actuals come from the monthly figures.
            </p>

            <Card
                title="Budget vs actual"
                actions={
                    <>
                        <a href={`/accounting/budgets/${budget.id}/export?format=pdf`} className={secondaryButtonClass}>
                            PDF
                        </a>
                        <a
                            href={`/accounting/budgets/${budget.id}/export?format=xlsx`}
                            className={secondaryButtonClass}
                        >
                            Excel
                        </a>
                    </>
                }
            >
                <BudgetVariance lines={budget.lines} />
            </Card>
        </AppLayout>
    );
}
