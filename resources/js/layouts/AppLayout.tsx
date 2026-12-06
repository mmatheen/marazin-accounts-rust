import { Form, Link, router, usePage } from '@inertiajs/react';
import { KeyRound, LogOut, Menu, Monitor, Moon, Sun, X } from 'lucide-react';
import { useEffect, useState, type ReactNode } from 'react';

import { Alert, Button, Field, Input, Modal, PageHeader, Tabs, cx, unitColour } from '@/components/ui';
import { navigation } from '@/navigation';

export interface Section {
    href: string;
    label: string;
}

interface Props {
    /** With a title the layout draws the page header; leave it out to draw your own `PageHeader`. */
    title?: ReactNode;
    description?: ReactNode;
    actions?: ReactNode;
    back?: { href: string; label: string };
    /** Sub-pages of this screen, drawn as tabs under the header. */
    sections?: Section[];
    /** Validation keys that aren't tied to a form field and should show as a page-level error. */
    pageErrorKeys?: string[];
    children: ReactNode;
}

/** The app shell from the old Marazin Accounts app: a sidebar in the selected unit's colour. */
export default function AppLayout({
    title,
    description,
    actions,
    back,
    sections = [],
    pageErrorKeys = [],
    children,
}: Props) {
    const page = usePage();
    const errors = (page.props.errors ?? {}) as Record<string, string>;
    const pageError = pageErrorKeys.map((key) => errors[key]).find(Boolean);
    const path = page.url.split('?')[0];
    const currentSection = sections.find((section) => path === section.href || path.startsWith(`${section.href}/`));
    const { units = [], unit } = page.props;
    const [menuOpen, setMenuOpen] = useState(false);
    const current = units.find((candidate) => candidate.id === unit);
    const scopeLabel = current?.name ?? 'All units';

    useEffect(() => setMenuOpen(false), [page.url]);

    const sidebar = (
        <>
            <Brand />
            <UnitSwitcher />
            <SideNav />
            <div className="mt-auto">
                <UserFoot />
            </div>
        </>
    );

    return (
        <div style={{ ['--unit' as string]: unitColour(current?.code) }} className="min-h-screen">
            <aside className="no-print fixed inset-y-0 left-0 z-30 hidden w-[248px] flex-col gap-5 overflow-y-auto bg-[var(--unit)] px-3 py-4 transition-colors duration-300 lg:flex">
                {sidebar}
            </aside>

            <header className="no-print sticky top-0 z-30 flex items-center gap-3 bg-[var(--unit)] px-4 py-2.5 text-white lg:hidden">
                <button
                    type="button"
                    onClick={() => setMenuOpen(true)}
                    aria-label="Open menu"
                    className="-ml-1 rounded p-1.5 hover:bg-white/10"
                >
                    <Menu size={20} />
                </button>
                <div className="min-w-0">
                    <div className="text-[13px] leading-tight font-semibold">Marazin Accounts</div>
                    <div className="truncate text-[11.5px] leading-tight text-white/70">{scopeLabel}</div>
                </div>
            </header>
            {menuOpen && (
                <div className="fixed inset-0 z-40 lg:hidden">
                    <div className="absolute inset-0 bg-black/40" onClick={() => setMenuOpen(false)} />
                    <aside className="absolute inset-y-0 left-0 flex w-[280px] flex-col gap-5 overflow-y-auto bg-[var(--unit)] px-3 py-4">
                        <button
                            type="button"
                            onClick={() => setMenuOpen(false)}
                            aria-label="Close menu"
                            className="absolute top-4 right-3 rounded p-1.5 text-white hover:bg-white/10"
                        >
                            <X size={18} />
                        </button>
                        {sidebar}
                    </aside>
                </div>
            )}

            <main className="lg:pl-[248px]">
                <div className="mx-auto max-w-[1240px] px-4 py-6 sm:px-6 lg:px-8 lg:py-8">
                    {title !== undefined && (
                        <PageHeader title={title} description={description} actions={actions} back={back} />
                    )}
                    {sections.length > 0 && (
                        <Tabs
                            value={currentSection?.href ?? ''}
                            items={sections.map((section) => ({
                                value: section.href,
                                label: section.label,
                                href: section.href,
                            }))}
                        />
                    )}
                    <div className="space-y-6">
                        {pageError && <Alert tone="bad">{pageError}</Alert>}
                        {children}
                    </div>
                </div>
            </main>
            <Toast />
        </div>
    );
}

function Brand() {
    return (
        <Link href="/dashboard" className="flex items-center gap-2.5 px-1.5">
            <span className="grid size-8 place-items-center rounded-md bg-white text-[15px] font-bold text-[var(--unit)]">
                M
            </span>
            <span className="leading-tight">
                <span className="block text-[14px] font-semibold text-white">Marazin Accounts</span>
                <span className="block text-[11.5px] text-white/60">Marazin (Pvt) Ltd</span>
            </span>
        </Link>
    );
}

const unitSubtitles: Record<string, string> = {
    MA: 'Academy books',
    SW: 'Billshop + marketinghub.lk',
};

function UnitSwitcher() {
    const { units = [], unit } = usePage().props;
    if (units.length === 0) return null;

    const options = [
        ...units.map((candidate) => ({
            id: candidate.id as number | null,
            code: candidate.code as string | null,
            label: candidate.name,
            sub: unitSubtitles[candidate.code] ?? candidate.code,
        })),
        ...(units.length > 1 ? [{ id: null, code: null, label: 'All units', sub: 'Company view' }] : []),
    ];
    const selected = unit ?? null;

    const choose = (id: number | null) => {
        if (id === selected) return;
        router.put('/selected-unit', { business_unit_id: id }, { preserveScroll: true });
    };

    return (
        <div className="flex flex-col gap-1" role="radiogroup" aria-label="Business unit">
            {options.map((option) => (
                <button
                    key={option.id ?? 'all'}
                    type="button"
                    role="radio"
                    aria-checked={selected === option.id}
                    onClick={() => choose(option.id)}
                    className={cx(
                        'flex items-center gap-2.5 rounded-md px-2.5 py-2 text-left transition-colors',
                        selected === option.id
                            ? 'bg-surface text-ink'
                            : 'text-white/80 hover:bg-white/10 hover:text-white',
                    )}
                >
                    <span
                        className="size-2.5 shrink-0 rounded-full border border-white/60"
                        style={{ background: unitColour(option.code) }}
                    />
                    <span className="min-w-0">
                        <span className="block text-[13.5px] leading-tight font-medium">{option.label}</span>
                        <span
                            className={cx(
                                'block text-[11.5px] leading-tight',
                                selected === option.id ? 'text-muted' : 'text-white/60',
                            )}
                        >
                            {option.sub}
                        </span>
                    </span>
                </button>
            ))}
        </div>
    );
}

function SideNav() {
    const page = usePage();
    const permissions = page.props.permissions ?? [];
    const pending = page.props.pendingApprovals ?? 0;
    const path = page.url.split('?')[0];

    return (
        <nav className="flex flex-col gap-5" aria-label="Main">
            {navigation.map((group) => {
                const items = group.items.filter((item) => !item.module || permissions.includes(item.module));
                if (items.length === 0) return null;
                return (
                    <div key={group.title}>
                        <div className="mb-1 px-2.5 text-[12px] text-white/55">{group.title}</div>
                        <ul className="flex flex-col gap-0.5">
                            {items.map((item) => {
                                const active = path === item.href || path.startsWith(`${item.href}/`);
                                const Icon = item.icon;
                                return (
                                    <li key={item.href}>
                                        <Link
                                            href={item.href}
                                            aria-current={active ? 'page' : undefined}
                                            className={cx(
                                                'flex items-center gap-2.5 rounded-md px-2.5 py-1.5 text-[13.5px] transition-colors',
                                                active
                                                    ? 'bg-black/25 font-medium text-white'
                                                    : 'text-white/80 hover:bg-white/10 hover:text-white',
                                            )}
                                        >
                                            <Icon size={17} />
                                            <span className="flex-1">{item.label}</span>
                                            {item.countsApprovals && pending > 0 && (
                                                <span className="rounded-full bg-white px-1.5 text-[11.5px] font-semibold text-[#17202b] tabular-nums">
                                                    {pending}
                                                </span>
                                            )}
                                        </Link>
                                    </li>
                                );
                            })}
                        </ul>
                    </div>
                );
            })}
        </nav>
    );
}

function initials(name: string): string {
    return name
        .split(/\s+/)
        .filter(Boolean)
        .slice(0, 2)
        .map((part) => part[0]?.toUpperCase())
        .join('');
}

function UserFoot() {
    const { auth } = usePage().props;
    if (!auth.user) return null;

    return (
        <div className="flex items-center gap-2 border-t border-white/15 pt-3">
            <span className="grid size-8 shrink-0 place-items-center rounded-full bg-white/15 text-xs font-semibold text-white">
                {initials(auth.user.name)}
            </span>
            <div className="min-w-0 flex-1">
                <div className="truncate text-[13px] font-medium text-white">{auth.user.name}</div>
                <div className="truncate text-[11.5px] text-white/60">{auth.roles?.join(', ')}</div>
            </div>
            <ChangePassword />
            <ThemeSwitch />
            <Link
                href="/logout"
                method="post"
                as="button"
                className="rounded p-1.5 text-white/70 hover:bg-white/10 hover:text-white"
                aria-label="Sign out"
                title="Sign out"
            >
                <LogOut size={16} />
            </Link>
        </div>
    );
}

function ChangePassword() {
    const [open, setOpen] = useState(false);
    return (
        <>
            <button
                type="button"
                onClick={() => setOpen(true)}
                className="rounded p-1.5 text-white/70 hover:bg-white/10 hover:text-white"
                aria-label="Change password"
                title="Change password"
            >
                <KeyRound size={16} />
            </button>
            <Modal open={open} onClose={() => setOpen(false)} title="Change password">
                <Form
                    action="/password"
                    method="put"
                    resetOnSuccess
                    onSuccess={() => setOpen(false)}
                    className="flex flex-col gap-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field label="Current password" error={errors.current_password}>
                                <Input name="current_password" type="password" autoComplete="current-password" />
                            </Field>
                            <Field label="New password" hint="At least 8 characters" error={errors.password}>
                                <Input name="password" type="password" autoComplete="new-password" />
                            </Field>
                            <Field label="New password again" error={errors.password_confirmation}>
                                <Input name="password_confirmation" type="password" autoComplete="new-password" />
                            </Field>
                            <div className="flex justify-end gap-2">
                                <Button onClick={() => setOpen(false)}>Cancel</Button>
                                <Button type="submit" variant="primary" disabled={processing}>
                                    Change password
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </Modal>
        </>
    );
}

type Theme = 'system' | 'light' | 'dark';
const nextTheme: Record<Theme, Theme> = { system: 'light', light: 'dark', dark: 'system' };
const themeLabels: Record<Theme, string> = {
    system: 'Theme follows your device',
    light: 'Light theme',
    dark: 'Dark theme',
};

/** Applies the theme saved in this browser; call once before the app renders. */
export function applySavedTheme() {
    const saved = localStorage.getItem('theme');
    if (saved === 'light' || saved === 'dark') document.documentElement.dataset.theme = saved;
}

function ThemeSwitch() {
    const [theme, setTheme] = useState<Theme>('system');

    useEffect(() => {
        const saved = localStorage.getItem('theme');
        if (saved === 'light' || saved === 'dark') setTheme(saved);
    }, []);

    const cycle = () => {
        const next = nextTheme[theme];
        setTheme(next);
        if (next === 'system') {
            localStorage.removeItem('theme');
            delete document.documentElement.dataset.theme;
        } else {
            localStorage.setItem('theme', next);
            document.documentElement.dataset.theme = next;
        }
    };

    const Icon = theme === 'dark' ? Moon : theme === 'light' ? Sun : Monitor;
    return (
        <button
            type="button"
            onClick={cycle}
            className="rounded p-1.5 text-white/70 hover:bg-white/10 hover:text-white"
            aria-label={themeLabels[theme]}
            title={`${themeLabels[theme]} (click to change)`}
        >
            <Icon size={16} />
        </button>
    );
}

function Toast() {
    const { flash } = usePage();
    const [visible, setVisible] = useState<string | null>(null);

    useEffect(() => {
        if (typeof flash.toast !== 'string') return;
        setVisible(flash.toast);
        const timer = setTimeout(() => setVisible(null), 6000);
        return () => clearTimeout(timer);
    }, [flash]);

    if (!visible) return null;
    return (
        <div className="no-print fixed right-4 bottom-4 z-50 max-w-sm" aria-live="polite">
            <div className="flex items-start gap-3 rounded-md border border-ok/30 bg-surface px-3.5 py-2.5 text-sm text-ink shadow-lg">
                <span className="mt-1.5 size-2 shrink-0 rounded-full bg-ok" />
                <span className="flex-1">{visible}</span>
                <button
                    type="button"
                    onClick={() => setVisible(null)}
                    aria-label="Dismiss"
                    className="text-muted hover:text-ink"
                >
                    <X size={14} />
                </button>
            </div>
        </div>
    );
}
