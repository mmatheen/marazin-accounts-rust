import {
    BookOpen,
    CalendarDays,
    ClipboardList,
    Contact,
    FileText,
    FolderKanban,
    Landmark,
    ListTree,
    Receipt,
    Repeat,
    Settings2,
    ShoppingBag,
    Truck,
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
    {
        title: 'Sales',
        items: [
            { href: '/sales/invoices', label: 'Invoices', icon: FileText, module: 'billing' },
            { href: '/sales/clients', label: 'Clients', icon: Contact, module: 'billing' },
            { href: '/sales/quotes', label: 'Quotes', icon: ClipboardList, module: 'billing' },
            { href: '/sales/recurring-invoices', label: 'Recurring invoices', icon: Repeat, module: 'billing' },
            { href: '/sales/projects', label: 'Projects', icon: FolderKanban, module: 'billing' },
        ],
    },
    {
        title: 'Purchases and banking',
        items: [
            { href: '/purchases/bills', label: 'Bills', icon: Receipt, module: 'purchases' },
            { href: '/purchases/expenses', label: 'Expenses', icon: ShoppingBag, module: 'purchases' },
            { href: '/purchases/vendors', label: 'Vendors', icon: Truck, module: 'purchases' },
            { href: '/banking', label: 'Banking', icon: Landmark, module: 'banking' },
        ],
    },
    {
        title: 'Accounting',
        items: [
            { href: '/accounting/reports', label: 'Financial reports', icon: ChartColumn, module: 'ledger' },
            { href: '/accounting/journals', label: 'Journals', icon: BookOpen, module: 'ledger' },
            { href: '/accounting/accounts', label: 'Chart of accounts', icon: ListTree, module: 'ledger' },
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
            { href: '/settings/accounting', label: 'Accounting settings', icon: Settings2, module: 'ledger' },
            { href: '/users', label: 'Users and roles', icon: ShieldCheck, module: 'users' },
            { href: '/audit', label: 'Audit log', icon: History, module: 'audit_log' },
        ],
    },
];
