import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import AppLayout from '@/layouts/AppLayout';

// The Academy group from the UI reference's navigation map.
const sections = [
    { href: '/academy/students', label: 'Students' },
    { href: '/academy/courses', label: 'Courses and batches' },
    { href: '/academy/collections', label: 'Fee collections' },
    { href: '/academy/refunds', label: 'Refunds' },
    { href: '/academy/pay', label: 'Mentor and agent pay' },
    { href: '/academy/mentors', label: 'Mentors' },
    { href: '/academy/sales-agents', label: 'Sales agents' },
];

export default function AcademyLayout({ title, children }: { title: string; children: ReactNode }) {
    return (
        <AppLayout sections={sections}>
            <Head title={title} />
            {children}
        </AppLayout>
    );
}
