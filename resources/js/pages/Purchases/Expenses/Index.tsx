import { Plus } from 'lucide-react';
import { useState } from 'react';

import BillForm from '@/components/accounting/BillForm';
import BillTable from '@/components/accounting/BillTable';
import { Pager } from '@/components/accounting/kit';
import { Button, Empty, FilterBar, PageHeader, Panel } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type {
    Abilities,
    AccountOption,
    Bill,
    CostCentreOption,
    MoneyOption,
    Paginated,
    Place,
    Unit,
    Vendor,
} from '@/types/accounting';

interface Props {
    expenses: Paginated<Bill>;
    vendors: Vendor[];
    units: Unit[];
    locations: Place[];
    accounts: AccountOption[];
    cost_centres: CostCentreOption[];
    money: MoneyOption[];
    today: string;
    can: Abilities;
}

export default function ExpensesIndex({ expenses, can, ...lookups }: Props) {
    const [adding, setAdding] = useState(false);
    return (
        <AppLayout>
            <PageHeader
                title="Expenses"
                description="Costs paid on the spot from a bank account, petty cash or a card, each with its receipt."
                actions={
                    can.create && (
                        <Button variant="primary" icon={<Plus size={16} />} onClick={() => setAdding(true)}>
                            New expense
                        </Button>
                    )
                }
            />
            <Panel flush>
                <FilterBar count={`${expenses.total} expenses`} />
                {expenses.data.length === 0 ? (
                    <Empty title="No expenses yet">Record an expense with its receipt; it posts once approved.</Empty>
                ) : (
                    <BillTable bills={expenses.data} vendors={lookups.vendors} kind="expense" />
                )}
                <Pager
                    page={expenses.current_page}
                    last={expenses.last_page}
                    href={(page) => `/purchases/expenses?page=${page}`}
                />
            </Panel>
            <BillForm open={adding} onClose={() => setAdding(false)} kind="expense" {...lookups} />
        </AppLayout>
    );
}
