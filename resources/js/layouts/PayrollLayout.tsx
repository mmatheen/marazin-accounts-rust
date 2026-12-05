import { Form, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

const sections = [
    { href: '/payroll/runs', label: 'Payroll runs' },
    { href: '/payroll/employees', label: 'Employees' },
    { href: '/payroll/attendance', label: 'Attendance' },
    { href: '/payroll/leave', label: 'Leave' },
    { href: '/payroll/loans', label: 'Loans and advances' },
    { href: '/payroll/reports', label: 'Returns and reports' },
];

export default function PayrollLayout({ title, children }: { title: string; children: ReactNode }) {
    const page = usePage();
    const { toast } = page.flash;
    const errors = page.props.errors as Record<string, string> | undefined;
    const pageError = errors?.run ?? errors?.period;

    return (
        <div className="min-h-screen bg-zinc-50">
            <header className="border-b border-zinc-200 bg-white">
                <div className="mx-auto flex max-w-7xl items-center justify-between gap-6 px-6 py-3">
                    <div className="flex items-center gap-6">
                        <Link href="/dashboard" className="font-semibold text-zinc-900">
                            Marazin
                        </Link>
                        <nav className="flex flex-wrap gap-1 text-sm">
                            {sections.map((section) => (
                                <Link
                                    key={section.href}
                                    href={section.href}
                                    className={`rounded px-2 py-1 ${
                                        page.url.startsWith(section.href)
                                            ? 'bg-zinc-900 text-white'
                                            : 'text-zinc-600 hover:bg-zinc-100'
                                    }`}
                                >
                                    {section.label}
                                </Link>
                            ))}
                        </nav>
                    </div>
                    <Form action="/logout" method="post">
                        <button type="submit" className="text-sm text-zinc-600 underline">
                            Log out
                        </button>
                    </Form>
                </div>
            </header>
            <main className="mx-auto max-w-7xl space-y-6 px-6 py-6">
                <h1 className="text-xl font-semibold text-zinc-900">{title}</h1>
                {typeof toast === 'string' && (
                    <div
                        role="status"
                        className="rounded border border-emerald-200 bg-emerald-50 px-4 py-2 text-sm text-emerald-800"
                    >
                        {toast}
                    </div>
                )}
                {pageError && (
                    <div
                        role="alert"
                        className="rounded border border-red-200 bg-red-50 px-4 py-2 text-sm text-red-800"
                    >
                        {pageError}
                    </div>
                )}
                {children}
            </main>
        </div>
    );
}
