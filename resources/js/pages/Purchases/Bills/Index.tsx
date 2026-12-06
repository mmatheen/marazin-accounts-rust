import { Plus } from 'lucide-react';
import { useState } from 'react';

import BillForm from '@/components/accounting/BillForm';
import BillTable from '@/components/accounting/BillTable';
import { Pager } from '@/components/accounting/kit';
import { billTabs } from '@/components/accounting/salesTabs';
import { Button, Empty, FilterBar, PageHeader, Panel, Tabs } from '@/components/ui';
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
    bills: Paginated<Bill>;
    tab: 'to_pay' | 'all';
    vendors: Vendor[];
    units: Unit[];
    locations: Place[];
    accounts: AccountOption[];
    cost_centres: CostCentreOption[];
    money: MoneyOption[];
    today: string;
    can: Abilities;
}

export default function BillsIndex({ bills, tab, can, ...lookups }: Props) {
    const [adding, setAdding] = useState(false);
    return (
        <AppLayout>
            <PageHeader
                title="Bills"
                description="Supplier bills to pay later. Approved bills post to the ledger and wait here until they are paid."
                actions={
                    can.create && (
                        <Button variant="primary" icon={<Plus size={16} />} onClick={() => setAdding(true)}>
                            New bill
                        </Button>
                    )
                }
            />
            <Tabs value={tab} items={billTabs} />
            <Panel flush>
                <FilterBar count={`${bills.total} bills`} />
                {bills.data.length === 0 ? (
                    <Empty title={tab === 'to_pay' ? 'Nothing to pay' : 'No bills yet'}>
                        {tab === 'to_pay'
                            ? 'Approved bills that still need paying show here.'
                            : 'Record a supplier bill when it arrives.'}
                    </Empty>
                ) : (
                    <BillTable bills={bills.data} vendors={lookups.vendors} kind="bill" />
                )}
                <Pager
                    page={bills.current_page}
                    last={bills.last_page}
                    href={(page) => `/purchases/bills?${tab === 'to_pay' ? 'open=true&' : ''}page=${page}`}
                />
            </Panel>
            <BillForm open={adding} onClose={() => setAdding(false)} kind="bill" {...lookups} />
        </AppLayout>
    );
}
