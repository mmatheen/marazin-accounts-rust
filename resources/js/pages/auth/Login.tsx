import { Form } from '@inertiajs/react';

import { Button, Checkbox, Field, Input } from '@/components/ui';

export default function Login() {
    return (
        <div
            style={{ ['--unit' as string]: 'var(--color-group)' }}
            className="flex min-h-screen items-center justify-center bg-canvas px-4"
        >
            <div className="w-full max-w-sm">
                <div className="mb-6 flex items-center gap-2.5">
                    <span className="grid size-9 place-items-center rounded-md bg-[var(--unit)] text-base font-bold text-white">
                        M
                    </span>
                    <div className="leading-tight">
                        <h1 className="text-[17px] font-semibold text-ink">Marazin Accounts</h1>
                        <p className="text-[12.5px] text-muted">Marazin (Pvt) Ltd</p>
                    </div>
                </div>
                <Form
                    action="/login"
                    method="post"
                    className="flex flex-col gap-4 rounded-lg border border-rule bg-surface p-6"
                >
                    {({ errors, processing }) => (
                        <>
                            <h2 className="text-base font-semibold">Sign in</h2>
                            <Field label="Email" error={errors.email}>
                                <Input name="email" type="email" autoComplete="username" />
                            </Field>
                            <Field label="Password" error={errors.password}>
                                <Input name="password" type="password" autoComplete="current-password" />
                            </Field>
                            <Checkbox name="remember" value="true" label="Remember me" />
                            <Button type="submit" variant="primary" disabled={processing} className="w-full">
                                Sign in
                            </Button>
                        </>
                    )}
                </Form>
            </div>
        </div>
    );
}
