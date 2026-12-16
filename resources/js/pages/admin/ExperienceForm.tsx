import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import {
    Field,
    FormActions,
    ImagesField,
    PageHeader,
    TextArea,
    TextInput,
    fromMonth,
    toMonth,
} from '../../components/admin';
import AdminLayout from '../../layouts/AdminLayout';
import type { Experience } from '../../types/portfolio';

export default function ExperienceForm({ experience }: { experience: Experience | null }) {
    // Files can't be sent with PUT, so an edit posts with _method, placed before the files so the server reads it first.
    const form = useForm({
        _method: experience ? 'put' : 'post',
        role: experience?.role ?? '',
        organization: experience?.organization ?? '',
        summary: experience?.summary ?? '',
        tags: experience?.tags.join(', ') ?? '',
        started_on: toMonth(experience?.started_on),
        ended_on: toMonth(experience?.ended_on),
        remove_certificates: [] as string[],
        certificate_files: [] as File[],
    });

    form.transform((data) => ({ ...data, started_on: fromMonth(data.started_on), ended_on: fromMonth(data.ended_on) }));

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post(experience ? `/admin/experiences/${experience.id}` : '/admin/experiences', { forceFormData: true });
    }

    return (
        <>
            <PageHeader title={experience ? 'Edit experience' : 'New experience'} />

            <form onSubmit={submit} className="flex max-w-2xl flex-col gap-5" noValidate>
                <div className="grid gap-5 sm:grid-cols-2">
                    <Field id="role" label="Role" error={form.errors.role}>
                        <TextInput
                            id="role"
                            value={form.data.role}
                            onChange={(event) => form.setData('role', event.target.value)}
                            error={form.errors.role}
                        />
                    </Field>
                    <Field id="organization" label="Organization" error={form.errors.organization}>
                        <TextInput
                            id="organization"
                            value={form.data.organization}
                            onChange={(event) => form.setData('organization', event.target.value)}
                            error={form.errors.organization}
                        />
                    </Field>
                </div>
                <Field id="summary" label="Summary" error={form.errors.summary}>
                    <TextArea
                        id="summary"
                        rows={4}
                        value={form.data.summary}
                        onChange={(event) => form.setData('summary', event.target.value)}
                        error={form.errors.summary}
                    />
                </Field>
                <Field id="tags" label="Tags" error={form.errors.tags} hint="Separate tags with commas.">
                    <TextInput
                        id="tags"
                        value={form.data.tags}
                        onChange={(event) => form.setData('tags', event.target.value)}
                        error={form.errors.tags}
                        hasHint
                    />
                </Field>
                <div className="grid gap-5 sm:grid-cols-2">
                    <Field id="started_on" label="Started" error={form.errors.started_on}>
                        <TextInput
                            id="started_on"
                            type="month"
                            value={form.data.started_on}
                            onChange={(event) => form.setData('started_on', event.target.value)}
                            error={form.errors.started_on}
                        />
                    </Field>
                    <Field
                        id="ended_on"
                        label="Ended"
                        error={form.errors.ended_on}
                        hint="Leave empty while you still work here."
                    >
                        <TextInput
                            id="ended_on"
                            type="month"
                            value={form.data.ended_on}
                            onChange={(event) => form.setData('ended_on', event.target.value)}
                            error={form.errors.ended_on}
                            hasHint
                        />
                    </Field>
                </div>

                <ImagesField
                    id="certificate_files"
                    legend="Certificates"
                    label="Add certificates"
                    hint="Opened from a link below the summary."
                    images={experience?.certificates ?? []}
                    alt={(number) => `Certificate ${number}, ${experience?.role}`}
                    removed={form.data.remove_certificates}
                    onRemovedChange={(removed) => form.setData('remove_certificates', removed)}
                    onFilesChange={(files) => form.setData('certificate_files', files)}
                    errors={form.errors}
                />

                <FormActions
                    processing={form.processing}
                    cancelHref="/admin/experiences"
                    label={experience ? 'Save experience' : 'Add experience'}
                />
            </form>
        </>
    );
}

ExperienceForm.layout = AdminLayout;
