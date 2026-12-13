import type { ButtonHTMLAttributes, InputHTMLAttributes, ReactNode, TextareaHTMLAttributes } from 'react';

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
