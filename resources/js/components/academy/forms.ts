import type { FormDataConvertible } from '@inertiajs/core';

type Data = Record<string, FormDataConvertible>;

/// Turns a form's text fields into the API's types: amounts typed in rupees become whole cents, percentages become
/// basis points, ids and counts become numbers, yes/no becomes a boolean. Blank fields are left out, so optional
/// ones arrive as null.
export function convert({
    cents = [],
    percent = [],
    ints = [],
    bools = [],
}: {
    cents?: string[];
    percent?: string[];
    ints?: string[];
    bools?: string[];
}) {
    return (data: Data): Data => {
        const out: Data = {};
        for (const [key, value] of Object.entries(data)) {
            if (value === '' || value === null || value === undefined) continue;
            if (typeof value !== 'string' && typeof value !== 'number') {
                out[key] = value;
                continue;
            }
            const text = String(value).replaceAll(',', '').trim();
            if (cents.includes(key)) out[key] = Math.round(Number(text) * 100);
            else if (percent.includes(key)) out[key] = Math.round(Number(text) * 100);
            else if (ints.includes(key)) out[key] = Number(text);
            else if (bools.includes(key)) out[key] = text === 'true' || text === 'on' || text === 'yes';
            else out[key] = value;
        }
        return out;
    };
}

export function today(): string {
    return new Date().toISOString().slice(0, 10);
}
