import type { ReactNode } from 'react';

import AppLayout from '@/layouts/AppLayout';

// The payroll sections live in the sidebar's Payroll group, so this layout only adds payroll's page-level errors.
export default function PayrollLayout({
    title,
    description,
    actions,
    back,
    children,
}: {
    title: ReactNode;
    description?: ReactNode;
    actions?: ReactNode;
    back?: { href: string; label: string };
    children: ReactNode;
}) {
    return (
        <AppLayout
            title={title}
            description={description}
            actions={actions}
            back={back}
            pageErrorKeys={['run', 'period']}
        >
            {children}
        </AppLayout>
    );
}
