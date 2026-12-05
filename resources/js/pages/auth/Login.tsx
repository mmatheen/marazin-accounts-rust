import { Form } from '@inertiajs/react';

export default function Login() {
    return (
        <div className="flex min-h-screen items-center justify-center bg-zinc-50">
            <Form action="/login" method="post" className="w-full max-w-sm space-y-4 rounded-lg bg-white p-8 shadow">
                {({ errors, processing }) => (
                    <>
                        <h1 className="text-xl font-semibold text-zinc-900">Marazin Accounts</h1>
                        <label className="block text-sm text-zinc-700">
                            Email
                            <input
                                name="email"
                                type="email"
                                autoComplete="username"
                                className="mt-1 w-full rounded border px-3 py-2"
                            />
                        </label>
                        {errors.email && <p className="text-sm text-red-600">{errors.email}</p>}
                        <label className="block text-sm text-zinc-700">
                            Password
                            <input
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                className="mt-1 w-full rounded border px-3 py-2"
                            />
                        </label>
                        <label className="flex items-center gap-2 text-sm text-zinc-700">
                            <input name="remember" type="checkbox" value="true" /> Remember me
                        </label>
                        <button
                            type="submit"
                            disabled={processing}
                            className="w-full rounded bg-zinc-900 py-2 text-white disabled:opacity-50"
                        >
                            Log in
                        </button>
                    </>
                )}
            </Form>
        </div>
    );
}
