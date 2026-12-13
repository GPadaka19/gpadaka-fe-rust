import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, PrimaryButton, TextInput } from '../../components/admin';

export default function Login() {
    const form = useForm({ email: '', password: '', remember: false });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post('/admin/login', { onFinish: () => form.reset('password') });
    }

    return (
        <main className="flex min-h-screen items-center justify-center bg-surface px-6 py-16">
            <div className="w-full max-w-sm bg-white p-8 sm:p-10">
                <a href="/" className="mb-8 flex items-center gap-2.5 font-semibold">
                    <span className="flex size-[30px] items-center justify-center bg-accent font-mono text-[13px] font-medium text-white">
                        gp
                    </span>
                    Gusti Padaka
                </a>
                <h1 className="mb-1.5 text-2xl font-bold tracking-[-0.03em]">Log in</h1>
                <p className="mb-8 text-[15px] text-muted">Edit the content of the site.</p>

                <form onSubmit={submit} className="flex flex-col gap-5" noValidate>
                    <Field id="email" label="Email" error={form.errors.email}>
                        <TextInput
                            id="email"
                            type="email"
                            name="email"
                            autoComplete="username"
                            autoFocus
                            required
                            value={form.data.email}
                            onChange={(event) => form.setData('email', event.target.value)}
                            error={form.errors.email}
                        />
                    </Field>
                    <Field id="password" label="Password" error={form.errors.password}>
                        <TextInput
                            id="password"
                            type="password"
                            name="password"
                            autoComplete="current-password"
                            required
                            value={form.data.password}
                            onChange={(event) => form.setData('password', event.target.value)}
                            error={form.errors.password}
                        />
                    </Field>
                    <label className="flex min-h-11 items-center gap-2.5 text-[15px]">
                        <input
                            type="checkbox"
                            name="remember"
                            checked={form.data.remember}
                            onChange={(event) => form.setData('remember', event.target.checked)}
                            className="size-4 accent-accent"
                        />
                        Keep me logged in
                    </label>
                    <PrimaryButton type="submit" disabled={form.processing} className="w-full">
                        {form.processing ? 'Logging in…' : 'Log in'}
                    </PrimaryButton>
                </form>
            </div>
        </main>
    );
}
