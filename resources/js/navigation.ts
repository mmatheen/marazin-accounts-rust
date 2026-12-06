import {
    CalendarDays,
    CalendarRange,
    ChartColumn,
    FileSpreadsheet,
    Fingerprint,
    HandCoins,
    Handshake,
    LayoutGrid,
    Settings,
    Target,
    Users,
    Wallet,
    type LucideIcon,
} from 'lucide-react';

import type { Module } from '@/types/shared';

export interface NavItem {
    href: string;
    label: string;
    icon: LucideIcon;
    /** Shown only to users who can view this module; leave out for pages everyone signed in may open. */
    module?: Module;
    /** Adds the pending approvals count as a pill. */
    countsApprovals?: boolean;
}

export interface NavGroup {
    title: string;
    items: NavItem[];
}

// Grouped like the old Marazin Accounts app (docs/UI-REFERENCE.md). Each module adds its own items
// to its group once its pages exist; empty groups are hidden.
export const navigation: NavGroup[] = [
    {
        title: 'Overview',
        items: [{ href: '/dashboard', label: 'Dashboard', icon: LayoutGrid }],
    },
    { title: 'Academy', items: [] },
    { title: 'Sales', items: [] },
    { title: 'Purchases and banking', items: [] },
    {
        title: 'Accounting',
        items: [
            { href: '/accounting/reports', label: 'Financial reports', icon: ChartColumn, module: 'ledger' },
            { href: '/accounting/budgets', label: 'Budgets', icon: Target, module: 'reports' },
            { href: '/investors', label: 'Investors', icon: Handshake, module: 'investors' },
            { href: '/accounting/monthly-figures', label: 'Monthly figures', icon: CalendarRange, module: 'reports' },
        ],
    },
    {
        title: 'Payroll',
        items: [
            { href: '/payroll/runs', label: 'Payroll runs', icon: Wallet, module: 'payroll' },
            { href: '/payroll/employees', label: 'Employees', icon: Users, module: 'employees' },
            { href: '/payroll/attendance', label: 'Attendance', icon: Fingerprint, module: 'attendance' },
            { href: '/payroll/leave', label: 'Leave', icon: CalendarDays, module: 'employees' },
            { href: '/payroll/loans', label: 'Loans and advances', icon: HandCoins, module: 'payroll' },
            { href: '/payroll/reports', label: 'Statutory and reports', icon: FileSpreadsheet, module: 'payroll' },
        ],
    },
    {
        title: 'Administration',
        items: [
            {
                href: '/payroll/settings/approval-rules',
                label: 'Payroll settings',
                icon: Settings,
                module: 'approvals',
            },
        ],
    },
];
