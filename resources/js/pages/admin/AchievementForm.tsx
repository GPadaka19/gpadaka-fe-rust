import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, FormActions, PageHeader, TextInput, fromMonth, toMonth } from '../../components/admin';
import AdminLayout from '../../layouts/AdminLayout';
import type { Achievement } from '../../types/portfolio';

export default function AchievementForm({ achievement }: { achievement: Achievement | null }) {
    const form = useForm({
        title: achievement?.title ?? '',
        achieved_on: toMonth(achievement?.achieved_on),
    });

    form.transform((data) => ({ ...data, achieved_on: fromMonth(data.achieved_on) }));

    function submit(event: FormEvent) {
        event.preventDefault();
        if (achievement) {
            form.put(`/admin/achievements/${achievement.id}`);
        } else {
            form.post('/admin/achievements');
        }
    }

    return (
        <>
            <PageHeader title={achievement ? 'Edit achievement' : 'New achievement'} />

            <form onSubmit={submit} className="flex max-w-2xl flex-col gap-5" noValidate>
                <Field
                    id="title"
                    label="Title"
                    error={form.errors.title}
                    hint="Like “3rd Place, AI and IoT · AMICTA 2024”."
                >
                    <TextInput
                        id="title"
                        value={form.data.title}
                        onChange={(event) => form.setData('title', event.target.value)}
                        error={form.errors.title}
                        hasHint
                    />
                </Field>
                <Field id="achieved_on" label="Month" error={form.errors.achieved_on}>
                    <TextInput
                        id="achieved_on"
                        type="month"
                        value={form.data.achieved_on}
                        onChange={(event) => form.setData('achieved_on', event.target.value)}
                        error={form.errors.achieved_on}
                        className="sm:max-w-60"
                    />
                </Field>

                <FormActions
                    processing={form.processing}
                    cancelHref="/admin/achievements"
                    label={achievement ? 'Save achievement' : 'Add achievement'}
                />
            </form>
        </>
    );
}

AchievementForm.layout = AdminLayout;
