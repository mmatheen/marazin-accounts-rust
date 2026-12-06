// Props shared with every page by `HandleInertiaRequests::share`.

import type {} from '@inertiajs/core';

export type Module =
    | 'users'
    | 'roles'
    | 'approvals'
    | 'audit_log'
    | 'settings'
    | 'employees'
    | 'attendance'
    | 'payroll'
    | 'ledger'
    | 'banking'
    | 'purchases'
    | 'billing'
    | 'academy'
    | 'investors'
    | 'reports';

export interface BusinessUnit {
    id: number;
    code: string;
    name: string;
}

export interface SharedProps {
    name: string;
    status?: string | null;
    auth: {
        user: { id: number; name: string; email: string } | null;
        roles?: string[];
    };
    permissions?: Module[];
    units?: BusinessUnit[];
    /** The unit picked in the sidebar switcher; `null` is the company view (all units). */
    unit?: number | null;
    pendingApprovals?: number;
}

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: SharedProps;
        flashDataType: { toast?: string };
    }
}
