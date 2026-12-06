import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import AppLayout from '@/layouts/AppLayout';

/// The app shell for Academy pages, which draw their own `PageHeader`. The Academy's items are in the sidebar
/// (`navigation.ts`).
export default function AcademyLayout({ title, children }: { title: string; children: ReactNode }) {
    return (
        <AppLayout>
            <Head title={title} />
            {children}
        </AppLayout>
    );
}
