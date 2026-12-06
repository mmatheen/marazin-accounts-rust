import { Form, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

export interface Section {
    href: string;
    label: string;
}

// One entry per module: where its link goes and the URL prefix its pages share. Each module's own layout passes
// its sections.
export const modules: (Section & { prefix: string })[] = [
    { href: '/academy/students', prefix: '/academy', label: 'Academy' },
    { href: '/payroll/runs', prefix: '/payroll', label: 'Payroll' },
];

interface Props {
    title?: string;
    sections?: Section[];
    // Validation keys that aren't tied to a form field and should show as a page-level error.
    pageErrorKeys?: string[];
    children: ReactNode;
}

export default function AppLayout({ title, sections = [], pageErrorKeys = [], children }: Props) {
    const page = usePage();
    const { toast } = page.flash;
    const errors = (page.props.errors ?? {}) as Record<string, string>;
    const pageError = pageErrorKeys.map((key) => errors[key]).find(Boolean);
    const isCurrent = (href: string) =>
        page.url === href || page.url.startsWith(`${href}/`) || page.url.startsWith(`${href}?`);

    return (
        <div className="min-h-screen bg-zinc-50">
            <header className="border-b border-zinc-200 bg-white">
                <div className="mx-auto flex max-w-7xl items-center justify-between gap-6 px-6 py-3">
                    <div className="flex items-center gap-6">
                        <Link href="/dashboard" className="font-semibold text-zinc-900">
                            Marazin
                        </Link>
                        <nav className="flex flex-wrap gap-1 text-sm" aria-label="Modules">
                            {modules.map((module) => (
                                <Link
                                    key={module.href}
                                    href={module.href}
                                    className={`rounded px-2 py-1 ${
                                        isCurrent(module.prefix)
                                            ? 'font-semibold text-zinc-900'
                                            : 'text-zinc-600 hover:bg-zinc-100'
                                    }`}
                                >
                                    {module.label}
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
                {sections.length > 0 && (
                    <nav className="mx-auto flex max-w-7xl flex-wrap gap-1 px-6 pb-3 text-sm" aria-label="Sections">
                        {sections.map((section) => (
                            <Link
                                key={section.href}
                                href={section.href}
                                className={`rounded px-2 py-1 ${
                                    isCurrent(section.href)
                                        ? 'bg-zinc-900 text-white'
                                        : 'text-zinc-600 hover:bg-zinc-100'
                                }`}
                            >
                                {section.label}
                            </Link>
                        ))}
                    </nav>
                )}
            </header>
            <main className="mx-auto max-w-7xl space-y-6 px-6 py-6">
                {title && <h1 className="text-xl font-semibold text-zinc-900">{title}</h1>}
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
