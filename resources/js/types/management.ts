// Shapes of the investor, budget, report and dashboard data as the Rust handlers serialize them. Decimals arrive as
// strings and dates as `YYYY-MM-DD`.

import type { Decimal } from '@/types/payroll';

export type ScopeType = 'unit' | 'course' | 'batch' | 'project' | 'product';
export type Metric =
    | 'revenue'
    | 'expenses'
    | 'net_profit_cash'
    | 'net_profit_accrual'
    | 'collections'
    | 'leads'
    | 'students'
    | 'first_payments';

export const metrics: { value: Metric; label: string; money: boolean }[] = [
    { value: 'revenue', label: 'Revenue', money: true },
    { value: 'expenses', label: 'Expenses', money: true },
    { value: 'net_profit_accrual', label: 'Net profit (accrual)', money: true },
    { value: 'net_profit_cash', label: 'Net profit (cash)', money: true },
    { value: 'collections', label: 'Collections', money: true },
    { value: 'leads', label: 'Leads', money: false },
    { value: 'students', label: 'Students', money: false },
    { value: 'first_payments', label: 'First payments', money: false },
];

export function metricLabel(metric: Metric): string {
    return metrics.find((m) => m.value === metric)?.label ?? metric;
}

export interface Investor {
    id: number;
    name: string;
    email: string | null;
    phone: string | null;
    user_id: number | null;
}

export interface Agreement {
    id: number;
    investor_id: number;
    reference: string;
    business_unit_id: number;
    scope_type: ScopeType;
    scope_id: number;
    scope_name: string;
    amount: Decimal;
    profit_share_percent: Decimal;
    starts_on: string;
    ends_on: string | null;
    payout_frequency: 'monthly' | 'quarterly' | 'half_yearly' | 'yearly';
    profit_basis: 'cash' | 'accrual';
    minimum_payout: 'none' | 'advance' | 'guaranteed';
    minimum_payout_amount: Decimal;
    carries_losses_forward: boolean;
}

export interface Statement {
    id: number;
    period: string;
    revenue: Decimal | null;
    expenses: Decimal | null;
    scope_profit: Decimal;
    loss_brought_forward: Decimal;
    profit_base: Decimal;
    share_amount: Decimal;
    advance_recovered: Decimal;
    minimum_top_up: Decimal;
    payout_due: Decimal;
    loss_carried_forward: Decimal;
    advance_outstanding: Decimal;
}

export interface Payout {
    id: number;
    paid_on: string;
    amount: Decimal;
    reference: string | null;
}

export interface AgreementDetail extends Agreement {
    statements: Statement[];
    payouts: Payout[];
    payable_balance: Decimal;
}

export interface Budget {
    id: number;
    name: string;
    business_unit_id: number;
    scope_type: ScopeType;
    scope_id: number;
    scope_name: string;
    starts_on: string;
}

export interface Variance {
    period: string;
    metric: Metric;
    budget: Decimal;
    actual: Decimal | null;
    variance: Decimal | null;
    variance_percent: Decimal | null;
    favourable: boolean | null;
}

export interface PeriodActual {
    id: number;
    business_unit_id: number;
    scope_type: ScopeType;
    scope_id: number;
    period: string;
    metric: Metric;
    amount: Decimal;
    source: string;
}

export type ReportCell =
    | { kind: 'empty' }
    | { kind: 'text'; value: string }
    | { kind: 'money' | 'count' | 'percent'; value: Decimal };

export interface Report {
    title: string;
    details: string[];
    columns: { heading: string; numeric: boolean }[];
    rows: { cells: ReportCell[]; style: 'normal' | 'section' | 'total' }[];
}

export interface AccountOption {
    id: number;
    code: string;
    name: string;
}

export interface UnitMonth {
    business_unit_id: number;
    code: string;
    name: string;
    revenue: Decimal | null;
    expenses: Decimal | null;
    net_profit: Decimal | null;
    collections: Decimal | null;
}

export interface OwnerDashboard {
    as_of: string;
    pending_approvals: number;
    units: UnitMonth[];
    collections_today: Decimal | null;
    bank_and_cash: Decimal | null;
    outstanding: Decimal | null;
}

export interface ApprovalRequest {
    id: number;
    transaction_type: string;
    business_unit_id: number;
    amount: Decimal;
    summary: string;
    current_level: number;
    total_levels: number;
    created_at: string;
}
