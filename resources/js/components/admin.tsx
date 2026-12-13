import { Link, router } from '@inertiajs/react';
import type { ButtonHTMLAttributes, InputHTMLAttributes, ReactNode, TextareaHTMLAttributes } from 'react';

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

export function Field({
    id,
    label,
    error,
    hint,
    children,
}: {
    id: string;
    label: string;
    error?: string;
    hint?: string;
    children: ReactNode;
}) {
    return (
        <div className="flex flex-col gap-1.5">
            <label htmlFor={id} className="text-sm font-medium">
                {label}
            </label>
            {children}
            {hint && !error && (
                <p id={`${id}-hint`} className="text-[13px] text-subtle">
                    {hint}
                </p>
            )}
            {error && (
                <p id={`${id}-error`} className="text-[13px] font-medium text-[#b42318]">
                    {error}
                </p>
            )}
        </div>
    );
}

const controlClass =
    'w-full border border-[#cfcfcf] bg-white px-3.5 py-2.5 text-[15px] outline-none focus:border-accent focus:ring-2 focus:ring-accent/25 aria-[invalid=true]:border-[#b42318]';

function describedBy(id: string | undefined, error: string | undefined, hint: boolean) {
    if (!id) {
        return undefined;
    }
    if (error) {
        return `${id}-error`;
    }
    return hint ? `${id}-hint` : undefined;
}

export function TextInput({
    error,
    hasHint = false,
    className = '',
    ...props
}: InputHTMLAttributes<HTMLInputElement> & { error?: string; hasHint?: boolean }) {
    return (
        <input
            aria-invalid={error ? true : undefined}
            aria-describedby={describedBy(props.id, error, hasHint)}
            className={`${controlClass} ${className}`}
            {...props}
        />
    );
}

export function TextArea({
    error,
    hasHint = false,
    className = '',
    ...props
}: TextareaHTMLAttributes<HTMLTextAreaElement> & { error?: string; hasHint?: boolean }) {
    return (
        <textarea
            aria-invalid={error ? true : undefined}
            aria-describedby={describedBy(props.id, error, hasHint)}
            className={`${controlClass} leading-relaxed ${className}`}
            {...props}
        />
    );
}

export function PrimaryButton({ children, className = '', ...props }: ButtonHTMLAttributes<HTMLButtonElement>) {
    return (
        <button
            className={`inline-flex min-h-11 items-center justify-center bg-accent px-5 font-medium text-white hover:bg-[#153cb3] disabled:opacity-60 ${className}`}
            {...props}
        >
            {children}
        </button>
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
