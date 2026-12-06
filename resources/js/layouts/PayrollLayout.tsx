import type { ReactNode } from 'react';

import AppLayout from '@/layouts/AppLayout';

const sections = [
    { href: '/payroll/runs', label: 'Payroll runs' },
    { href: '/payroll/employees', label: 'Employees' },
    { href: '/payroll/attendance', label: 'Attendance' },
    { href: '/payroll/leave', label: 'Leave' },
    { href: '/payroll/loans', label: 'Loans and advances' },
    { href: '/payroll/reports', label: 'Returns and reports' },
];

export default function PayrollLayout({ title, children }: { title: string; children: ReactNode }) {
    return (
        <AppLayout title={title} sections={sections} pageErrorKeys={['run', 'period']}>
            {children}
        </AppLayout>
    );
}
