import {
    BookOpen,
    CalendarDays,
    CalendarRange,
    ChartColumn,
    FileSpreadsheet,
    Fingerprint,
    GraduationCap,
    HandCoins,
    Handshake,
    History,
    LayoutGrid,
    Megaphone,
    Presentation,
    ReceiptText,
    Settings,
    ShieldCheck,
    Undo2,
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
    {
        title: 'Academy',
        items: [
            { href: '/academy/students', label: 'Students', icon: GraduationCap, module: 'academy' },
            { href: '/academy/courses', label: 'Courses and batches', icon: BookOpen, module: 'academy' },
            { href: '/academy/collections', label: 'Fee collections', icon: ReceiptText, module: 'academy' },
            { href: '/academy/refunds', label: 'Refunds', icon: Undo2, module: 'academy' },
            { href: '/academy/pay', label: 'Mentor and agent pay', icon: HandCoins, module: 'academy' },
            { href: '/academy/mentors', label: 'Mentors', icon: Presentation, module: 'academy' },
            { href: '/academy/sales-agents', label: 'Sales agents', icon: Megaphone, module: 'academy' },
        ],
    },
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
            { href: '/users', label: 'Users and roles', icon: ShieldCheck, module: 'users' },
            { href: '/audit', label: 'Audit log', icon: History, module: 'audit_log' },
        ],
    },
];
