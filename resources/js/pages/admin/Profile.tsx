import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, FormActions, PageHeader, TextArea, TextInput } from '../../components/admin';
import AdminLayout from '../../layouts/AdminLayout';
import type { Profile as ProfileModel } from '../../types/portfolio';

export default function Profile({ profile }: { profile: ProfileModel }) {
    const form = useForm({
        name: profile.name,
        role: profile.role,
        tagline: profile.tagline,
        location: profile.location,
        email: profile.email,
        github_url: profile.github_url,
        linkedin_url: profile.linkedin_url,
        resume_url: profile.resume_url ?? '',
        about: profile.about,
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.put('/admin/profile', { preserveScroll: true });
    }

    const text = (field: Exclude<keyof typeof form.data, 'about'>, label: string, type = 'text', hint?: string) => (
        <Field id={field} label={label} error={form.errors[field]} hint={hint}>
            <TextInput
                id={field}
                type={type}
                value={form.data[field]}
                onChange={(event) => form.setData(field, event.target.value)}
                error={form.errors[field]}
                hasHint={hint !== undefined}
            />
        </Field>
    );

    return (
        <>
            <PageHeader title="Profile" description="The header, the about section and the contact links." />

            <form onSubmit={submit} className="flex max-w-2xl flex-col gap-5" noValidate>
                <div className="grid gap-5 sm:grid-cols-2">
                    {text('name', 'Name')}
                    {text('role', 'Role')}
                </div>
                {text('tagline', 'Tagline', 'text', 'One sentence under your name, also used as the page description.')}
                <Field id="about" label="About" error={form.errors.about} hint="Leave a blank line between paragraphs.">
                    <TextArea
                        id="about"
                        rows={8}
                        value={form.data.about}
                        onChange={(event) => form.setData('about', event.target.value)}
                        error={form.errors.about}
                        hasHint
                    />
                </Field>
                <div className="grid gap-5 sm:grid-cols-2">
                    {text('location', 'Location')}
                    {text('email', 'Email', 'email')}
                    {text('github_url', 'GitHub URL', 'url')}
                    {text('linkedin_url', 'LinkedIn URL', 'url')}
                </div>
                {text(
                    'resume_url',
                    'Résumé URL',
                    'url',
                    'Optional. The Résumé button links to LinkedIn when this is empty.',
                )}

                <FormActions processing={form.processing} cancelHref="/admin" label="Save profile" />
            </form>
        </>
    );
}

Profile.layout = AdminLayout;
