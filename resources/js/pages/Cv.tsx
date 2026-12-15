import { Link, useForm, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import type { FormEvent } from 'react';

import { Field, PrimaryButton, TextArea, TextInput } from '../components/form';
import { DownloadIcon, SiteFooter, SiteHeader } from '../components/site';
import { Turnstile } from '../components/turnstile';
import { track } from '../analytics';
import type { CvDownload, CvPage } from '../types/portfolio';

function isDownload(value: unknown): value is CvDownload {
    return typeof value === 'object' && value !== null && 'url' in value && 'name' in value;
}

export default function Cv({ profile, available, site_key, purposes }: CvPage) {
    const flash = usePage().flash.cv;
    const download = isDownload(flash) ? flash : null;

    return (
        <>
            <SiteHeader profile={profile} />

            <main
                id="top"
                className="mx-auto flex max-w-6xl flex-col gap-12 px-6 pt-12 pb-24 sm:px-8 lg:flex-row lg:gap-16 lg:pt-[72px]"
            >
                <aside className="flex flex-col gap-6 lg:sticky lg:top-12 lg:w-[340px] lg:shrink-0 lg:self-start">
                    <Link href="/" className="self-start py-2 font-mono text-[13px] text-subtle hover:text-accent">
                        ← Home
                    </Link>
                    <h1 className="text-[44px] leading-[1.02] font-bold tracking-[-0.035em] sm:text-[52px]">
                        Download my CV
                    </h1>
                    <p className="text-lg leading-relaxed text-muted">
                        Tell me a little about who you are and what you have in mind, and the download starts right
                        away.
                    </p>
                    <p className="text-[15px] leading-relaxed text-subtle">
                        I only use these details to know who&apos;s reading. No mailing lists. Rather talk first? Email{' '}
                        <a
                            href={`mailto:${profile.email}`}
                            onClick={() => track('contact', { method: 'email' })}
                            className="text-accent underline underline-offset-4"
                        >
                            {profile.email}
                        </a>
                        .
                    </p>
                </aside>

                <div className="min-w-0 flex-1 lg:max-w-[640px]">
                    {download ? (
                        <Thanks download={download} />
                    ) : available && site_key ? (
                        <RequestForm siteKey={site_key} purposes={purposes} />
                    ) : (
                        <div className="flex flex-col gap-3 bg-surface p-8">
                            <h2 className="text-xl font-semibold">The CV isn&apos;t available right now</h2>
                            <p className="leading-relaxed text-muted">
                                Email me at{' '}
                                <a
                                    href={`mailto:${profile.email}`}
                                    onClick={() => track('contact', { method: 'email' })}
                                    className="text-accent underline underline-offset-4"
                                >
                                    {profile.email}
                                </a>{' '}
                                and I&apos;ll send it over.
                            </p>
                        </div>
                    )}
                </div>
            </main>

            <SiteFooter profile={profile} label="Contact" />
        </>
    );
}

function Thanks({ download }: { download: CvDownload }) {
    // Count the request and start the download once, as soon as the page shows the confirmation.
    useEffect(() => {
        track('generate_lead', { lead_source: 'cv_request' });
        window.location.assign(download.url);
    }, [download.url]);

    return (
        <div role="status" className="flex flex-col items-start gap-5 bg-accent-soft p-8">
            <h2 className="text-2xl font-bold tracking-[-0.02em]">Thanks, {download.name}.</h2>
            <p className="leading-relaxed text-muted">
                Your download should start in a moment. If it doesn&apos;t, use the button below. The link works for 15
                minutes.
            </p>
            <a
                href={download.url}
                className="inline-flex min-h-11 items-center gap-2 bg-accent px-5 font-medium text-white hover:bg-[#153cb3]"
            >
                <DownloadIcon />
                Download the CV
            </a>
            <Link href="/" className="py-2 text-[15px] text-accent underline underline-offset-4">
                Back to the home page
            </Link>
        </div>
    );
}

function RequestForm({ siteKey, purposes }: { siteKey: string; purposes: CvPage['purposes'] }) {
    const form = useForm({
        name: '',
        email: '',
        organization: '',
        purpose: '',
        message: '',
        turnstile: '',
    });
    const [resetKey, setResetKey] = useState(0);
    const errors: Partial<Record<string, string>> = form.errors;

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post('/cv', {
            preserveScroll: true,
            // The Turnstile token is spent either way, so a failed attempt needs a fresh one.
            onError: () => setResetKey((key) => key + 1),
        });
    }

    return (
        <form onSubmit={submit} className="flex flex-col gap-5" noValidate>
            {errors.form && (
                <p role="alert" className="bg-[#fdecea] px-4 py-3 text-[15px] font-medium text-[#b42318]">
                    {errors.form}
                </p>
            )}

            <div className="grid gap-5 sm:grid-cols-2">
                <Field id="name" label="Name" error={form.errors.name}>
                    <TextInput
                        id="name"
                        autoComplete="name"
                        required
                        value={form.data.name}
                        onChange={(event) => {
                            form.setData('name', event.target.value);
                            form.clearErrors('name');
                        }}
                        error={form.errors.name}
                    />
                </Field>
                <Field id="email" label="Email" error={form.errors.email}>
                    <TextInput
                        id="email"
                        type="email"
                        autoComplete="email"
                        required
                        value={form.data.email}
                        onChange={(event) => {
                            form.setData('email', event.target.value);
                            form.clearErrors('email');
                        }}
                        error={form.errors.email}
                    />
                </Field>
            </div>

            <Field
                id="organization"
                label="Company or organization"
                error={form.errors.organization}
                hint="On your own? Write “Independent”."
            >
                <TextInput
                    id="organization"
                    autoComplete="organization"
                    required
                    value={form.data.organization}
                    onChange={(event) => {
                        form.setData('organization', event.target.value);
                        form.clearErrors('organization');
                    }}
                    error={form.errors.organization}
                    hasHint
                />
            </Field>

            <fieldset
                className="flex flex-col gap-2"
                aria-describedby={form.errors.purpose ? 'purpose-error' : undefined}
            >
                <legend className="mb-1.5 text-sm font-medium">What&apos;s it for?</legend>
                {purposes.map((purpose) => {
                    const checked = form.data.purpose === purpose.value;
                    return (
                        <label
                            key={purpose.value}
                            className={`flex min-h-12 cursor-pointer items-center gap-3 border px-4 py-3 text-[15px] ${
                                checked ? 'border-accent bg-accent-soft' : 'border-[#cfcfcf] hover:border-ink'
                            }`}
                        >
                            <input
                                type="radio"
                                name="purpose"
                                value={purpose.value}
                                checked={checked}
                                onChange={() => {
                                    form.setData('purpose', purpose.value);
                                    form.clearErrors('purpose');
                                }}
                                className="size-4 shrink-0 accent-accent"
                            />
                            {purpose.label}
                        </label>
                    );
                })}
                {form.errors.purpose && (
                    <p id="purpose-error" className="text-[13px] font-medium text-[#b42318]">
                        {form.errors.purpose}
                    </p>
                )}
            </fieldset>

            <Field id="message" label="What do you have in mind?" error={form.errors.message}>
                <TextArea
                    id="message"
                    required
                    rows={4}
                    value={form.data.message}
                    onChange={(event) => {
                        form.setData('message', event.target.value);
                        form.clearErrors('message');
                    }}
                    error={form.errors.message}
                />
            </Field>

            <div className="flex flex-col gap-1.5">
                <Turnstile
                    siteKey={siteKey}
                    resetKey={resetKey}
                    onToken={(token) => form.setData('turnstile', token)}
                />
                {form.errors.turnstile && (
                    <p role="alert" className="text-[13px] font-medium text-[#b42318]">
                        {form.errors.turnstile}
                    </p>
                )}
            </div>

            <div className="border-t border-line pt-6">
                <PrimaryButton type="submit" disabled={form.processing} className="gap-2">
                    <DownloadIcon />
                    {form.processing ? 'Checking…' : 'Download CV'}
                </PrimaryButton>
            </div>
        </form>
    );
}
