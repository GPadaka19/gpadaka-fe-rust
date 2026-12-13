import { router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { EmptyState, Field, PageHeader, PrimaryButton } from '../../components/admin';
import AdminLayout from '../../layouts/AdminLayout';
import type { CvRequestRow } from '../../types/portfolio';

const dateTime = new Intl.DateTimeFormat('en-GB', {
    dateStyle: 'medium',
    timeStyle: 'short',
    timeZone: 'Asia/Jakarta',
});

export default function Cv({ uploaded_at, requests }: { uploaded_at: string | null; requests: CvRequestRow[] }) {
    const form = useForm({ cv_file: null as File | null });

    function upload(event: FormEvent) {
        event.preventDefault();
        form.post('/admin/cv', { forceFormData: true, onSuccess: () => form.reset() });
    }

    function remove() {
        if (window.confirm('Take the CV down? The form says it isn’t available until you upload a new one.')) {
            router.delete('/admin/cv', { preserveScroll: true });
        }
    }

    function removeRequest(request: CvRequestRow) {
        if (window.confirm(`Delete ${request.name}’s request? This can’t be undone.`)) {
            router.delete(`/admin/cv/requests/${request.id}`, { preserveScroll: true });
        }
    }

    return (
        <>
            <PageHeader title="CV" description="Visitors download it from /cv after the form and the bot check." />

            <section className="mb-12 flex flex-col gap-5 bg-surface p-6">
                {uploaded_at ? (
                    <div className="flex flex-wrap items-center justify-between gap-3">
                        <p className="text-[15px]">
                            <span className="font-medium">Live.</span>{' '}
                            <span className="text-muted">Uploaded {dateTime.format(new Date(uploaded_at))}.</span>
                        </p>
                        <div className="flex items-center">
                            <a
                                href="/admin/cv/file"
                                target="_blank"
                                rel="noreferrer"
                                className="inline-flex min-h-11 items-center px-3 text-sm font-medium text-accent hover:underline hover:underline-offset-4"
                            >
                                Open
                            </a>
                            <button
                                type="button"
                                onClick={remove}
                                className="inline-flex min-h-11 items-center px-3 text-sm font-medium text-[#b42318] hover:underline hover:underline-offset-4"
                            >
                                Remove
                            </button>
                        </div>
                    </div>
                ) : (
                    <p className="text-[15px] text-muted">
                        No CV yet: the Résumé button links to LinkedIn until you upload one.
                    </p>
                )}

                <form onSubmit={upload} className="flex flex-col items-start gap-4" noValidate>
                    <Field
                        id="cv_file"
                        label={uploaded_at ? 'Replace with' : 'Upload'}
                        error={form.errors.cv_file}
                        hint="PDF, up to 5 MB."
                    >
                        <input
                            id="cv_file"
                            type="file"
                            accept="application/pdf"
                            onChange={(event) => form.setData('cv_file', event.target.files?.[0] ?? null)}
                            aria-describedby={form.errors.cv_file ? 'cv_file-error' : 'cv_file-hint'}
                            className="text-[15px] file:mr-4 file:min-h-11 file:cursor-pointer file:border-0 file:bg-accent-soft file:px-4 file:font-medium file:text-accent"
                        />
                    </Field>
                    <PrimaryButton type="submit" disabled={form.processing || !form.data.cv_file}>
                        {form.processing ? 'Uploading…' : 'Upload'}
                    </PrimaryButton>
                </form>
            </section>

            <h2 className="mb-4 text-xl font-bold tracking-[-0.02em]">
                Requests <span className="font-mono text-base font-medium text-subtle">{requests.length}</span>
            </h2>
            {requests.length === 0 ? (
                <EmptyState>Nobody has asked for the CV yet.</EmptyState>
            ) : (
                <ul className="flex flex-col border-t border-line">
                    {requests.map((request) => (
                        <li
                            key={request.id}
                            className="flex flex-wrap justify-between gap-x-6 gap-y-2 border-b border-line py-4"
                        >
                            <div className="flex min-w-0 flex-col gap-1">
                                <span className="font-semibold">
                                    {request.name}
                                    {request.organization && (
                                        <span className="font-normal text-muted"> · {request.organization}</span>
                                    )}
                                </span>
                                <a
                                    href={`mailto:${request.email}`}
                                    className="self-start text-[15px] text-accent hover:underline hover:underline-offset-4"
                                >
                                    {request.email}
                                </a>
                                <span className="text-[15px] text-muted">{request.purpose}</span>
                                {request.message && (
                                    <p className="mt-1 max-w-[560px] text-[15px] leading-relaxed whitespace-pre-line">
                                        {request.message}
                                    </p>
                                )}
                                <span className="font-mono text-xs text-subtle">
                                    {dateTime.format(new Date(request.created_at))}
                                    {request.downloaded_at ? ' · downloaded' : ' · not downloaded yet'}
                                </span>
                            </div>
                            <button
                                type="button"
                                onClick={() => removeRequest(request)}
                                className="inline-flex min-h-11 items-center self-start px-3 text-sm font-medium text-[#b42318] hover:underline hover:underline-offset-4"
                            >
                                Delete
                            </button>
                        </li>
                    ))}
                </ul>
            )}
        </>
    );
}

Cv.layout = AdminLayout;
