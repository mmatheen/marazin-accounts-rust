import { usePage } from '@inertiajs/react';

import { inputClass } from '@/components/ui';
import type { Person, Unit } from '@/types/payroll';

export * from '@/components/ui';

export function personName(people: Person[], id: number | null | undefined): string {
    const person = people.find((p) => p.id === id);
    return person ? `${person.name} (${person.employee_no})` : `#${id ?? '?'}`;
}

export function unitCode(units: Unit[], id: number): string {
    return units.find((u) => u.id === id)?.code ?? `#${id}`;
}

export function PersonSelect({
    people,
    name = 'employee_id',
    optional = false,
}: {
    people: Person[];
    name?: string;
    optional?: boolean;
}) {
    return (
        <select name={name} className={inputClass} defaultValue="">
            <option value="" disabled={!optional}>
                {optional ? 'Nobody' : 'Choose a person'}
            </option>
            {people.map((person) => (
                <option key={person.id} value={person.id}>
                    {person.name} ({person.employee_no})
                </option>
            ))}
        </select>
    );
}

export function UnitSelect({ units, name = 'business_unit_id' }: { units: Unit[]; name?: string }) {
    const { unit } = usePage().props;
    const preferred = units.find((candidate) => candidate.id === unit) ?? units[0];
    return (
        <select name={name} className={inputClass} defaultValue={preferred?.id}>
            {units.map((unit) => (
                <option key={unit.id} value={unit.id}>
                    {unit.code} · {unit.name}
                </option>
            ))}
        </select>
    );
}
