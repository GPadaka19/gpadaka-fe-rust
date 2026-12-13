import { Link, router } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { PrimaryButton } from './form';

export { Field, PrimaryButton, TextArea, TextInput } from './form';

export function PageHeader({
    title,
    description,
    action,
}: {
    title: string;
    description?: string;
    action?: ReactNode;
}) {
    return (
        <div className="mb-8 flex flex-wrap items-end justify-between gap-4">
            <div className="flex flex-col gap-1.5">
                <h1 className="text-3xl font-bold tracking-[-0.03em]">{title}</h1>
                {description && <p className="text-[15px] text-muted">{description}</p>}
            </div>
            {action}
        </div>
    );
}

export function TonalLink({ href, children }: { href: string; children: ReactNode }) {
    return (
        <Link
            href={href}
            className="inline-flex min-h-11 items-center bg-accent-soft px-5 font-medium text-accent hover:bg-accent hover:text-white"
        >
            {children}
        </Link>
    );
}

export function FormActions({
    processing,
    cancelHref,
    label,
}: {
    processing: boolean;
    cancelHref: string;
    label: string;
}) {
    return (
        <div className="flex flex-wrap items-center gap-3 border-t border-line pt-6">
            <PrimaryButton type="submit" disabled={processing}>
                {processing ? 'Saving…' : label}
            </PrimaryButton>
            <Link href={cancelHref} className="inline-flex min-h-11 items-center px-3 text-muted hover:text-ink">
                Cancel
            </Link>
        </div>
    );
}

export function DeleteButton({ url, name }: { url: string; name: string }) {
    function remove() {
        if (window.confirm(`Delete “${name}”? This can't be undone.`)) {
            router.delete(url, { preserveScroll: true });
        }
    }

    return (
        <button
            type="button"
            onClick={remove}
            className="inline-flex min-h-11 items-center px-3 text-sm font-medium text-[#b42318] hover:underline hover:underline-offset-4"
        >
            Delete
        </button>
    );
}

export function EditLink({ href }: { href: string }) {
    return (
        <Link
            href={href}
            className="inline-flex min-h-11 items-center px-3 text-sm font-medium text-accent hover:underline hover:underline-offset-4"
        >
            Edit
        </Link>
    );
}

export function EmptyState({ children }: { children: ReactNode }) {
    return <p className="bg-surface px-6 py-10 text-center text-muted">{children}</p>;
}

/** "2025-10-01" from the server, "2025-10" for an <input type="month">... */
export function toMonth(date: string | null | undefined) {
    return date ? date.slice(0, 7) : '';
}

/** Back to a full date for the server, which stores the first of the month. */
export function fromMonth(month: string) {
    return month ? `${month}-01` : null;
}

export function formatMonth(date: string) {
    const [year, month] = date.split('-');
    const names = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
    return `${names[Number(month) - 1]} ${year}`;
}
