import { Link } from '@inertiajs/react';
import { Check, X } from 'lucide-react';
import {
    useEffect,
    useRef,
    type ButtonHTMLAttributes,
    type InputHTMLAttributes,
    type ReactNode,
    type SelectHTMLAttributes,
    type TextareaHTMLAttributes,
} from 'react';

import type { BusinessUnit } from '@/types/shared';

export const cx = (...classes: (string | false | null | undefined)[]) => classes.filter(Boolean).join(' ');

const lkr = new Intl.NumberFormat('en-LK', { minimumFractionDigits: 2, maximumFractionDigits: 2 });

/** Formats an amount in rupees; decimals arrive from Rust as strings. */
export function formatLkr(value: string | number | null | undefined): string {
    const number = typeof value === 'string' ? Number(value) : (value ?? 0);
    return lkr.format(Number.isFinite(number) ? number : 0);
}

export const formatMoney = formatLkr;

export function formatMonth(date: string): string {
    const [year, month] = date.split('-').map(Number);
    return new Date(Date.UTC(year, month - 1, 1)).toLocaleDateString('en-GB', {
        month: 'long',
        year: 'numeric',
        timeZone: 'UTC',
    });
}

/** The CSS colour of a business unit, or of the company view when `code` is missing. */
export function unitColour(code: string | null | undefined): string {
    if (code === 'MA') return 'var(--color-academy)';
    if (code === 'SW') return 'var(--color-software)';
    return 'var(--color-group)';
}

type ButtonProps = ButtonHTMLAttributes<HTMLButtonElement> & {
    variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
    size?: 'sm' | 'md';
    icon?: ReactNode;
};

export function buttonClasses(variant: ButtonProps['variant'] = 'secondary', size: ButtonProps['size'] = 'md') {
    return cx(
        'inline-flex items-center justify-center gap-1.5 rounded-md font-medium whitespace-nowrap transition-colors disabled:cursor-not-allowed disabled:opacity-45',
        size === 'sm' ? 'h-8 px-2.5 text-[13px]' : 'h-9 px-3.5 text-sm',
        variant === 'primary' && 'bg-[var(--unit)] text-white hover:brightness-110',
        variant === 'secondary' && 'border border-rule-strong bg-surface text-ink hover:bg-sunken',
        variant === 'ghost' && 'text-muted hover:bg-sunken hover:text-ink',
        variant === 'danger' && 'border border-bad/40 bg-surface text-bad hover:bg-bad-soft',
    );
}

export function Button({ variant, size, icon, className, children, type = 'button', ...rest }: ButtonProps) {
    return (
        <button {...rest} type={type} className={cx(buttonClasses(variant, size), className)}>
            {icon}
            {children}
        </button>
    );
}

const tones = {
    neutral: 'bg-group-soft text-muted',
    ok: 'bg-ok-soft text-ok',
    warn: 'bg-warn-soft text-warn',
    bad: 'bg-bad-soft text-bad',
    info: 'bg-info-soft text-info',
};
export type Tone = keyof typeof tones;

/** A coloured label. Pass `value` with a backend status (such as `pending_approval`) to pick tone and wording. */
export function Badge({ tone = 'neutral', value, children }: { tone?: Tone; value?: string; children?: ReactNode }) {
    if (value !== undefined) return <StatusBadge value={value} />;
    return (
        <span
            className={cx(
                'inline-flex items-center rounded px-1.5 py-0.5 text-xs font-medium whitespace-nowrap',
                tones[tone],
            )}
        >
            {children}
        </span>
    );
}

const statuses: Record<string, [Tone, string]> = {
    draft: ['neutral', 'Draft'],
    calculated: ['info', 'Calculated'],
    pending: ['warn', 'Pending'],
    pending_approval: ['warn', 'Awaiting approval'],
    submitted: ['warn', 'Awaiting approval'],
    approved: ['ok', 'Approved'],
    locked: ['ok', 'Locked'],
    paid: ['ok', 'Paid'],
    issued: ['info', 'Issued'],
    active: ['ok', 'Active'],
    rejected: ['bad', 'Rejected'],
    void: ['bad', 'Void'],
    overdue: ['bad', 'Overdue'],
};

/** A badge for a status value as the backend sends it, such as `pending_approval`. */
export function StatusBadge({ value }: { value: string }) {
    const [tone, label] = statuses[value] ?? ['neutral', humanize(value)];
    return (
        <span
            className={cx(
                'inline-flex items-center rounded px-1.5 py-0.5 text-xs font-medium whitespace-nowrap',
                tones[tone],
            )}
        >
            {label}
        </span>
    );
}

export function humanize(value: string): string {
    const text = value.replaceAll('_', ' ');
    return text.charAt(0).toUpperCase() + text.slice(1);
}

export function Field({
    label,
    hint,
    error,
    children,
    className,
}: {
    label: string;
    hint?: string;
    error?: string;
    children: ReactNode;
    className?: string;
}) {
    return (
        <label className={cx('flex flex-col gap-1', className)}>
            <span className="text-[13px] font-medium text-ink">{label}</span>
            {children}
            {hint && !error && <span className="text-xs text-faint">{hint}</span>}
            {error && <span className="text-xs text-bad">{error}</span>}
        </label>
    );
}

export const controlClasses =
    'h-9 rounded-md border border-rule-strong bg-surface px-2.5 text-sm text-ink placeholder:text-faint focus:border-[var(--unit)] focus:outline-none';
const widthOf = (className?: string) => (/(^|\s)(w-|max-w-)/.test(className ?? '') ? '' : 'w-full');

export const inputClass = `w-full ${controlClasses}`;
export const buttonClass = buttonClasses('primary');
export const secondaryButtonClass = buttonClasses('secondary');

export const Input = ({ className, ...props }: InputHTMLAttributes<HTMLInputElement>) => (
    <input {...props} className={cx(controlClasses, widthOf(className), className)} />
);

export const Select = ({ className, children, ...props }: SelectHTMLAttributes<HTMLSelectElement>) => (
    <select {...props} className={cx(controlClasses, widthOf(className), 'pr-7', className)}>
        {children}
    </select>
);

export const Textarea = ({ className, ...props }: TextareaHTMLAttributes<HTMLTextAreaElement>) => (
    <textarea {...props} className={cx(controlClasses, 'h-auto min-h-20 w-full py-2', className)} />
);

export function Checkbox({
    label,
    className,
    ...props
}: InputHTMLAttributes<HTMLInputElement> & { label?: ReactNode }) {
    return (
        <label
            className={cx(
                'inline-flex items-center gap-2 text-sm',
                props.disabled ? 'opacity-50' : 'cursor-pointer',
                className,
            )}
        >
            <input {...props} type="checkbox" className="size-4 accent-[var(--unit)]" />
            {label}
        </label>
    );
}

export function PageHeader({
    title,
    description,
    actions,
    back,
}: {
    title: ReactNode;
    description?: ReactNode;
    actions?: ReactNode;
    back?: { href: string; label: string };
}) {
    return (
        <div className="mb-6 flex flex-col gap-3 sm:flex-row sm:items-end sm:justify-between">
            <div className="min-w-0">
                {back && (
                    <Link href={back.href} className="mb-1 inline-block text-[13px] text-muted hover:text-ink">
                        ← {back.label}
                    </Link>
                )}
                <h1 className="text-[22px] leading-tight font-semibold tracking-[-0.01em] text-ink">{title}</h1>
                {description && <p className="mt-1 max-w-[70ch] text-sm text-muted">{description}</p>}
            </div>
            {actions && <div className="flex flex-wrap gap-2">{actions}</div>}
        </div>
    );
}

export function Panel({
    title,
    actions,
    children,
    className,
    flush,
}: {
    title?: ReactNode;
    actions?: ReactNode;
    children: ReactNode;
    className?: string;
    flush?: boolean;
}) {
    return (
        <section className={cx('rounded-lg border border-rule bg-surface', className)}>
            {(title || actions) && (
                <header className="flex items-center justify-between gap-3 border-b border-rule px-4 py-3">
                    <h2 className="text-[15px] font-semibold text-ink">{title}</h2>
                    {actions && <div className="flex flex-wrap items-center gap-2">{actions}</div>}
                </header>
            )}
            <div className={flush ? '' : 'p-4'}>{children}</div>
        </section>
    );
}

/** A padded `Panel`, as the first module screens call it. */
export function Card({ title, actions, children }: { title?: string; actions?: ReactNode; children: ReactNode }) {
    return (
        <Panel title={title} actions={actions}>
            {children}
        </Panel>
    );
}

/** A filter row at the top of a flush list panel: search, selects, and a count on the right. */
export function FilterBar({ children, count }: { children?: ReactNode; count?: ReactNode }) {
    return (
        <div className="flex flex-wrap items-center gap-3 border-b border-rule px-4 py-3">
            {children}
            {count && <span className="ml-auto text-[13px] text-muted">{count}</span>}
        </div>
    );
}

const tableClasses =
    'w-full border-collapse text-sm [&_td]:border-b [&_td]:border-rule [&_td]:px-3 [&_td]:py-2.5 [&_td]:align-top [&_th]:border-b [&_th]:border-rule-strong [&_th]:bg-sunken [&_th]:px-3 [&_th]:py-2 [&_th]:text-left [&_th]:text-[12.5px] [&_th]:font-medium [&_th]:text-muted [&_th.num]:text-right [&_tbody_tr:hover]:bg-sunken [&_tr:last-child_td]:border-b-0';

/**
 * A data table. Either write `<thead>`/`<tbody>` yourself, or pass `head` (column titles) and the rows as
 * children, with `empty` shown when there are none.
 */
export function Table({
    head,
    empty,
    children,
    className,
}: {
    head?: string[];
    empty?: string;
    children: ReactNode;
    className?: string;
}) {
    if (!head) {
        return (
            <div className={cx('overflow-x-auto', className)}>
                <table className={tableClasses}>{children}</table>
            </div>
        );
    }
    const hasRows = Array.isArray(children) ? children.length > 0 : Boolean(children);
    return (
        <div className={cx('overflow-x-auto', className)}>
            <table className={tableClasses}>
                <thead>
                    <tr>
                        {head.map((cell) => (
                            <th key={cell}>{cell}</th>
                        ))}
                    </tr>
                </thead>
                <tbody>
                    {hasRows ? (
                        children
                    ) : (
                        <tr>
                            <td colSpan={head.length} className="py-8 text-center text-muted">
                                {empty ?? 'Nothing here yet.'}
                            </td>
                        </tr>
                    )}
                </tbody>
            </table>
        </div>
    );
}

export function Cell({ children, right = false }: { children: ReactNode; right?: boolean }) {
    return <td className={right ? 'num' : ''}>{children}</td>;
}

export function Money({
    value,
    muted,
    className,
}: {
    value: string | number | null | undefined;
    muted?: boolean;
    className?: string;
}) {
    const zero = Number(value ?? 0) === 0;
    return <span className={cx('tabular-nums', muted && zero && 'text-faint', className)}>{formatLkr(value)}</span>;
}

export function Empty({ title, children, action }: { title: string; children?: ReactNode; action?: ReactNode }) {
    return (
        <div className="flex flex-col items-start gap-2 px-4 py-10 sm:items-center sm:text-center">
            <p className="font-medium text-ink">{title}</p>
            {children && <p className="max-w-[52ch] text-sm text-muted">{children}</p>}
            {action && <div className="mt-2">{action}</div>}
        </div>
    );
}

export function Modal({
    open,
    onClose,
    title,
    children,
    footer,
    wide,
}: {
    open: boolean;
    onClose: () => void;
    title: string;
    children: ReactNode;
    footer?: ReactNode;
    wide?: boolean;
}) {
    const ref = useRef<HTMLDialogElement>(null);
    useEffect(() => {
        const dialog = ref.current;
        if (!dialog) return;
        if (open && !dialog.open) dialog.showModal();
        if (!open && dialog.open) dialog.close();
    }, [open]);
    return (
        <dialog
            ref={ref}
            onClose={onClose}
            onClick={(event) => event.target === ref.current && onClose()}
            className={cx(
                'm-auto w-[calc(100%-32px)] rounded-lg border border-rule bg-surface p-0 text-ink backdrop:bg-black/40',
                wide ? 'max-w-4xl' : 'max-w-lg',
            )}
        >
            {open && (
                <div className="flex max-h-[85vh] flex-col">
                    <header className="flex items-center justify-between border-b border-rule px-5 py-3.5">
                        <h2 className="text-base font-semibold">{title}</h2>
                        <button
                            type="button"
                            onClick={onClose}
                            className="rounded p-1 text-muted hover:bg-sunken"
                            aria-label="Close"
                        >
                            <X size={18} />
                        </button>
                    </header>
                    <div className="overflow-y-auto px-5 py-4">{children}</div>
                    {footer && (
                        <footer className="flex justify-end gap-2 border-t border-rule px-5 py-3">{footer}</footer>
                    )}
                </div>
            )}
        </dialog>
    );
}

type TabItem<T extends string> = { value: T; label: ReactNode; href?: string };

/** Underlined tabs. Give items an `href` to make each tab a page visit instead of local state. */
export function Tabs<T extends string>({
    value,
    onChange,
    items,
}: {
    value: T;
    onChange?: (value: T) => void;
    items: TabItem<T>[];
}) {
    const classes = (active: boolean) =>
        cx(
            '-mb-px border-b-2 px-3 py-2 text-sm whitespace-nowrap',
            active ? 'border-[var(--unit)] font-medium text-ink' : 'border-transparent text-muted hover:text-ink',
        );
    return (
        <div className="mb-4 flex gap-1 overflow-x-auto border-b border-rule" role="tablist">
            {items.map((item) =>
                item.href ? (
                    <Link
                        key={item.value}
                        href={item.href}
                        role="tab"
                        aria-selected={value === item.value}
                        className={classes(value === item.value)}
                    >
                        {item.label}
                    </Link>
                ) : (
                    <button
                        key={item.value}
                        type="button"
                        role="tab"
                        aria-selected={value === item.value}
                        onClick={() => onChange?.(item.value)}
                        className={classes(value === item.value)}
                    >
                        {item.label}
                    </button>
                ),
            )}
        </div>
    );
}

export function Figure({ label, value, sub }: { label: string; value: ReactNode; sub?: ReactNode }) {
    return (
        <div className="min-w-0">
            <div className="text-[13px] text-muted">{label}</div>
            <div className="mt-0.5 text-[22px] leading-tight font-semibold tabular-nums">{value}</div>
            {sub && <div className="mt-0.5 text-xs text-faint">{sub}</div>}
        </div>
    );
}

/** A row of `Figure`s on a panel, four across on wide screens. */
export function FigureStrip({ children }: { children: ReactNode }) {
    return (
        <div className="mb-6 grid grid-cols-2 gap-x-6 gap-y-5 rounded-lg border border-rule bg-surface p-5 md:grid-cols-4">
            {children}
        </div>
    );
}

/** Workflow progress as pills: done steps filled in the unit colour, the current one outlined. */
export function Stepper({ steps, done }: { steps: readonly string[]; done: number }) {
    return (
        <ol className="flex flex-wrap items-center gap-x-1 gap-y-2">
            {steps.map((label, index) => (
                <li key={label} className="flex items-center gap-1">
                    <span
                        className={cx(
                            'inline-flex h-6 items-center gap-1 rounded-full px-2 text-[12px] whitespace-nowrap',
                            index < done
                                ? 'bg-[var(--unit)] text-white'
                                : index === done
                                  ? 'border border-[var(--unit)] text-ink'
                                  : 'border border-rule text-faint',
                        )}
                    >
                        {index < done && <Check size={12} strokeWidth={3} />}
                        {label}
                    </span>
                    {index < steps.length - 1 && (
                        <span className={cx('h-px w-3', index < done ? 'bg-[var(--unit)]' : 'bg-rule')} />
                    )}
                </li>
            ))}
        </ol>
    );
}

export function UnitTag({ unit }: { unit: Pick<BusinessUnit, 'code' | 'name'> | undefined }) {
    if (!unit) return null;
    return (
        <span className="inline-flex items-center gap-1.5 text-[13px] whitespace-nowrap text-muted">
            <span className="size-2 rounded-full" style={{ background: unitColour(unit.code) }} />
            {unit.name}
        </span>
    );
}

export function Alert({ tone = 'info', children }: { tone?: Exclude<Tone, 'neutral'>; children: ReactNode }) {
    const styles = {
        ok: 'border-ok/30 bg-ok-soft text-ok',
        warn: 'border-warn/30 bg-warn-soft text-warn',
        bad: 'border-bad/30 bg-bad-soft text-bad',
        info: 'border-info/30 bg-info-soft text-info',
    };
    return (
        <div
            role={tone === 'bad' ? 'alert' : 'status'}
            className={cx('rounded-md border px-4 py-2.5 text-sm', styles[tone])}
        >
            {children}
        </div>
    );
}
