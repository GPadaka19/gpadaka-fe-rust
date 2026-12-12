import type { ReactNode, SVGProps } from 'react';

export function SectionHeading({ number, children }: { number: string; children: ReactNode }) {
    return (
        <h2 className="mb-6 font-mono text-[13px] font-medium tracking-[0.08em] text-subtle uppercase">
            <span className="text-accent">{number}</span> / {children}
        </h2>
    );
}

export function Tags({ items }: { items: string[] }) {
    return (
        <ul className="flex flex-wrap gap-1.5" aria-label="Technologies">
            {items.map((item) => (
                <li key={item} className="bg-accent-soft px-2.5 py-1 font-mono text-xs text-accent">
                    {item}
                </li>
            ))}
        </ul>
    );
}

type IconProps = SVGProps<SVGSVGElement>;

function Icon({ children, ...props }: IconProps) {
    return (
        <svg
            width="20"
            height="20"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.8"
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
            {...props}
        >
            {children}
        </svg>
    );
}

export function GitHubIcon(props: IconProps) {
    return (
        <Icon {...props}>
            <path d="M9 19c-4.3 1.4-4.3-2.5-6-3m12 5v-3.5c0-1 .1-1.4-.5-2 2.8-.3 5.5-1.4 5.5-6a4.6 4.6 0 0 0-1.3-3.2 4.2 4.2 0 0 0-.1-3.2s-1.1-.3-3.5 1.3a12.3 12.3 0 0 0-6.2 0C6.5 2.8 5.4 3.1 5.4 3.1a4.2 4.2 0 0 0-.1 3.2A4.6 4.6 0 0 0 4 9.5c0 4.6 2.7 5.7 5.5 6-.6.6-.6 1.2-.5 2V21" />
        </Icon>
    );
}

export function LinkedInIcon(props: IconProps) {
    return (
        <Icon {...props}>
            <path d="M16 8a6 6 0 0 1 6 6v7h-4v-7a2 2 0 0 0-4 0v7h-4v-7a6 6 0 0 1 6-6z" />
            <rect x="2" y="9" width="4" height="12" />
            <circle cx="4" cy="4" r="2" />
        </Icon>
    );
}

export function MailIcon(props: IconProps) {
    return (
        <Icon {...props}>
            <rect x="3" y="5" width="18" height="14" />
            <path d="m3 7 9 6 9-6" />
        </Icon>
    );
}

export function ArrowUpRightIcon(props: IconProps) {
    return (
        <Icon width="16" height="16" {...props}>
            <path d="M7 17 17 7M8 7h9v9" />
        </Icon>
    );
}
