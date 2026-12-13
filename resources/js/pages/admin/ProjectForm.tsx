import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, FormActions, PageHeader, TextArea, TextInput } from '../../components/admin';
import AdminLayout from '../../layouts/AdminLayout';
import type { Project } from '../../types/portfolio';

export default function ProjectForm({ project }: { project: Project | null }) {
    // Files can't be sent with PUT, so an edit posts with _method, placed before the file so the server reads it first.
    const form = useForm({
        _method: project ? 'put' : 'post',
        slug: project?.slug ?? '',
        name: project?.name ?? '',
        summary: project?.summary ?? '',
        description: project?.description ?? '',
        tags: project?.tags.join(', ') ?? '',
        url: project?.url ?? '',
        repo_url: project?.repo_url ?? '',
        position: project?.position ?? 0,
        remove_image: false,
        image_file: null as File | null,
        remove_gallery: [] as string[],
        gallery_files: [] as File[],
    });
    // Each file is checked on its own, so an error can come back for gallery_files.2 rather than the whole list.
    const galleryError =
        form.errors.gallery_files ??
        Object.entries(form.errors).find(([field]) => field.startsWith('gallery_files.'))?.[1];

    function toggleRemoval(screenshot: string, remove: boolean) {
        form.setData(
            'remove_gallery',
            remove
                ? [...form.data.remove_gallery, screenshot]
                : form.data.remove_gallery.filter((other) => other !== screenshot),
        );
    }

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post(project ? `/admin/projects/${project.id}` : '/admin/projects', { forceFormData: true });
    }

    return (
        <>
            <PageHeader title={project ? 'Edit project' : 'New project'} />

            <form onSubmit={submit} className="flex max-w-2xl flex-col gap-5" noValidate>
                <div className="grid gap-5 sm:grid-cols-2">
                    <Field id="name" label="Name" error={form.errors.name}>
                        <TextInput
                            id="name"
                            value={form.data.name}
                            onChange={(event) => form.setData('name', event.target.value)}
                            error={form.errors.name}
                        />
                    </Field>
                    <Field
                        id="slug"
                        label="Slug"
                        error={form.errors.slug}
                        hint="Lowercase letters, numbers and dashes."
                    >
                        <TextInput
                            id="slug"
                            value={form.data.slug}
                            onChange={(event) => form.setData('slug', event.target.value)}
                            error={form.errors.slug}
                            hasHint
                            className="font-mono"
                        />
                    </Field>
                </div>
                <Field id="summary" label="Summary" error={form.errors.summary}>
                    <TextArea
                        id="summary"
                        rows={3}
                        value={form.data.summary}
                        onChange={(event) => form.setData('summary', event.target.value)}
                        error={form.errors.summary}
                    />
                </Field>
                <Field
                    id="description"
                    label="Write-up"
                    error={form.errors.description}
                    hint="Optional. Shown on the project's page, in Markdown: ## for a heading, - for a list, [text](https://…) for a link. Leave a blank line between paragraphs."
                >
                    <TextArea
                        id="description"
                        rows={12}
                        value={form.data.description}
                        onChange={(event) => form.setData('description', event.target.value)}
                        error={form.errors.description}
                        hasHint
                        className="font-mono text-sm"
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
                    <Field id="url" label="Live URL" error={form.errors.url} hint="Optional.">
                        <TextInput
                            id="url"
                            type="url"
                            value={form.data.url}
                            onChange={(event) => form.setData('url', event.target.value)}
                            error={form.errors.url}
                            hasHint
                        />
                    </Field>
                    <Field id="repo_url" label="Source URL" error={form.errors.repo_url} hint="Optional.">
                        <TextInput
                            id="repo_url"
                            type="url"
                            value={form.data.repo_url}
                            onChange={(event) => form.setData('repo_url', event.target.value)}
                            error={form.errors.repo_url}
                            hasHint
                        />
                    </Field>
                </div>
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

                <fieldset className="flex flex-col gap-3">
                    <legend className="mb-1.5 text-sm font-medium">Cover screenshot</legend>
                    {project?.image && !form.data.remove_image && !form.data.image_file && (
                        <img
                            src={project.image}
                            alt={`Current screenshot of ${project.name}`}
                            className="aspect-[16/10] w-64 border border-line object-cover"
                        />
                    )}
                    <Field
                        id="image_file"
                        label={project?.image ? 'Replace with' : 'Upload'}
                        error={form.errors.image_file}
                        hint="Shown on the home page and at the top of the project page. PNG, JPG or WebP, up to 4 MB."
                    >
                        <input
                            id="image_file"
                            type="file"
                            accept="image/png,image/jpeg,image/webp"
                            onChange={(event) => form.setData('image_file', event.target.files?.[0] ?? null)}
                            aria-describedby={form.errors.image_file ? 'image_file-error' : 'image_file-hint'}
                            className="text-[15px] file:mr-4 file:min-h-11 file:cursor-pointer file:border-0 file:bg-accent-soft file:px-4 file:font-medium file:text-accent"
                        />
                    </Field>
                    {project?.image && (
                        <label className="flex min-h-11 items-center gap-2.5 text-[15px]">
                            <input
                                type="checkbox"
                                checked={form.data.remove_image}
                                onChange={(event) => form.setData('remove_image', event.target.checked)}
                                className="size-4 accent-accent"
                            />
                            Remove the current screenshot
                        </label>
                    )}
                </fieldset>

                <fieldset className="flex flex-col gap-3">
                    <legend className="mb-1.5 text-sm font-medium">More screenshots</legend>
                    {project && project.gallery.length > 0 && (
                        <ul className="grid grid-cols-2 gap-3 sm:grid-cols-3">
                            {project.gallery.map((screenshot, index) => (
                                <li key={screenshot} className="flex flex-col gap-1">
                                    <img
                                        src={screenshot}
                                        alt={`Screenshot ${index + 1} of ${project.name}`}
                                        className={`aspect-[16/10] w-full border border-line object-cover ${form.data.remove_gallery.includes(screenshot) ? 'opacity-40' : ''}`}
                                    />
                                    <label className="flex min-h-11 items-center gap-2.5 text-[15px]">
                                        <input
                                            type="checkbox"
                                            checked={form.data.remove_gallery.includes(screenshot)}
                                            onChange={(event) => toggleRemoval(screenshot, event.target.checked)}
                                            className="size-4 accent-accent"
                                        />
                                        Remove
                                    </label>
                                </li>
                            ))}
                        </ul>
                    )}
                    <Field
                        id="gallery_files"
                        label="Add screenshots"
                        error={galleryError}
                        hint="Shown below the write-up. Choose several at once, up to 10, each PNG, JPG or WebP up to 4 MB."
                    >
                        <input
                            id="gallery_files"
                            type="file"
                            multiple
                            accept="image/png,image/jpeg,image/webp"
                            onChange={(event) => form.setData('gallery_files', Array.from(event.target.files ?? []))}
                            aria-describedby={galleryError ? 'gallery_files-error' : 'gallery_files-hint'}
                            className="text-[15px] file:mr-4 file:min-h-11 file:cursor-pointer file:border-0 file:bg-accent-soft file:px-4 file:font-medium file:text-accent"
                        />
                    </Field>
                </fieldset>

                <FormActions
                    processing={form.processing}
                    cancelHref="/admin/projects"
                    label={project ? 'Save project' : 'Add project'}
                />
            </form>
        </>
    );
}

ProjectForm.layout = AdminLayout;
