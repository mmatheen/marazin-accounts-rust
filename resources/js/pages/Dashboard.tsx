import { Form, Link } from '@inertiajs/react';

interface Props {
    name: string;
}

export default function Dashboard({ name }: Props) {
    return (
        <div className="min-h-screen bg-zinc-50 p-8">
            <div className="flex items-center justify-between">
                <h1 className="text-xl font-semibold text-zinc-900">Hello, {name}</h1>
                <Form action="/logout" method="post">
                    <button type="submit" className="text-sm text-zinc-600 underline">
                        Log out
                    </button>
                </Form>
            </div>
            <nav className="mt-6 flex gap-3 text-sm">
                <Link href="/payroll/runs" className="rounded border border-zinc-300 bg-white px-3 py-2 text-zinc-800">
                    Payroll
                </Link>
            </nav>
        </div>
    );
}
