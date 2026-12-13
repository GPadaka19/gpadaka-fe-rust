import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, FormActions, PageHeader, TextArea, TextInput } from '../../components/admin';
import AdminLayout from '../../layouts/AdminLayout';
import type { FocusArea } from '../../types/portfolio';

export default function FocusAreaForm({ focus_area }: { focus_area: FocusArea | null }) {
    const form = useForm({
        title: focus_area?.title ?? '',
        description: focus_area?.description ?? '',
        position: focus_area?.position ?? 0,
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        if (focus_area) {
            form.put(`/admin/focus-areas/${focus_area.id}`);
        } else {
            form.post('/admin/focus-areas');
        }
    }

    return (
        <>
            <PageHeader title={focus_area ? 'Edit focus area' : 'New focus area'} />

            <form onSubmit={submit} className="flex max-w-2xl flex-col gap-5" noValidate>
                <Field id="title" label="Title" error={form.errors.title}>
                    <TextInput
                        id="title"
                        value={form.data.title}
                        onChange={(event) => form.setData('title', event.target.value)}
                        error={form.errors.title}
                    />
                </Field>
                <Field id="description" label="Description" error={form.errors.description}>
                    <TextArea
                        id="description"
                        rows={3}
                        value={form.data.description}
                        onChange={(event) => form.setData('description', event.target.value)}
                        error={form.errors.description}
                    />
                </Field>
                <Field id="position" label="Position" error={form.errors.position} hint="Lower numbers come first.">
                    <TextInput
                        id="position"
                        type="number"
                        min={0}
                        max={1000}
                        value={form.data.position}
                        onChange={(event) => form.setData('position', event.target.valueAsNumber || 0)}
                        error={form.errors.position}
                        hasHint
                        className="sm:max-w-40"
                    />
                </Field>

                <FormActions
                    processing={form.processing}
                    cancelHref="/admin/focus-areas"
                    label={focus_area ? 'Save focus area' : 'Add focus area'}
                />
            </form>
        </>
    );
}

FocusAreaForm.layout = AdminLayout;
