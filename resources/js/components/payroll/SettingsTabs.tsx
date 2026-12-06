import { Tabs } from '@/components/ui';

export type SettingsTab = 'pay_rules' | 'statutory' | 'approvals';

/** The payroll settings sub-views, each its own page. */
export default function SettingsTabs({ value }: { value: SettingsTab }) {
    return (
        <Tabs
            value={value}
            items={[
                { value: 'pay_rules', label: 'Pay rules', href: '/payroll/settings/pay-rules' },
                { value: 'statutory', label: 'EPF, ETF and APIT', href: '/payroll/settings/statutory' },
                { value: 'approvals', label: 'Approval rules', href: '/payroll/settings/approval-rules' },
            ]}
        />
    );
}
