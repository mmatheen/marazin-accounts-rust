import { Link } from '@inertiajs/react';

export interface Tab {
    key: string;
    label: string;
    href?: string;
}

// Underlined tabs for sub-views of one screen. With `href` each tab is a page visit; otherwise `onSelect` switches
// in place.
export default function Tabs({
    tabs,
    current,
    onSelect,
}: {
    tabs: Tab[];
    current: string;
    onSelect?: (key: string) => void;
}) {
    const className = (key: string) =>
        `-mb-px whitespace-nowrap border-b-2 px-3 py-2 text-sm ${
            key === current ? 'border-current font-medium text-ink' : 'border-transparent text-muted hover:text-ink'
        }`;

    return (
        <nav className="flex gap-1 overflow-x-auto border-b border-rule" aria-label="Views">
            {tabs.map((tab) =>
                tab.href ? (
                    <Link
                        key={tab.key}
                        href={tab.href}
                        className={className(tab.key)}
                        aria-current={tab.key === current ? 'page' : undefined}
                    >
                        {tab.label}
                    </Link>
                ) : (
                    <button
                        key={tab.key}
                        type="button"
                        className={className(tab.key)}
                        aria-pressed={tab.key === current}
                        onClick={() => onSelect?.(tab.key)}
                    >
                        {tab.label}
                    </button>
                ),
            )}
        </nav>
    );
}
