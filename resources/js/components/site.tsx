import { Link } from '@inertiajs/react';
import { useEffect } from 'react';
import type { ReactNode, SVGProps } from 'react';

import { track } from '../analytics';
import type { Contact } from '../types/portfolio';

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

export function DownloadIcon(props: IconProps) {
    return (
        <Icon width="18" height="18" {...props}>
            <path d="M12 4v11m0 0-4.5-4.5M12 15l4.5-4.5M5 19h14" />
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

export function CertificateIcon(props: IconProps) {
    return (
        <Icon width="16" height="16" {...props}>
            <circle cx="12" cy="9" r="5" />
            <path d="m8.8 13-1.3 8 4.5-2.5 4.5 2.5-1.3-8" />
        </Icon>
    );
}

export function CloseIcon(props: IconProps) {
    return (
        <Icon {...props}>
            <path d="M6 6l12 12M18 6 6 18" />
        </Icon>
    );
}

export function ChevronLeftIcon(props: IconProps) {
    return (
        <Icon {...props}>
            <path d="m15 5-7 7 7 7" />
        </Icon>
    );
}

export function ChevronRightIcon(props: IconProps) {
    return (
        <Icon {...props}>
            <path d="m9 5 7 7-7 7" />
        </Icon>
    );
}

/**
 * Scrolls smoothly to a section when an in-page link (`#about`) is clicked. This isn't CSS
 * `scroll-behavior: smooth`, because Inertia's own scrolling (to the top of a new page, or back to where
 * you were) would then animate too, showing the next page slide up from the middle.
 */
export function useSmoothAnchors() {
    useEffect(() => {
        function onClick(event: MouseEvent) {
            if (
                event.defaultPrevented ||
                event.button !== 0 ||
                event.metaKey ||
                event.ctrlKey ||
                event.shiftKey ||
                event.altKey
            ) {
                return;
            }

            const link = event.target instanceof Element ? event.target.closest('a[href^="#"]') : null;
            const target = link ? document.getElementById(link.getAttribute('href')!.slice(1)) : null;
            if (!target) {
                return;
            }

            event.preventDefault();
            const reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
            target.scrollIntoView({ behavior: reduceMotion ? 'auto' : 'smooth' });
            // Keep Inertia's state on the history entry, or the back button loses the page.
            window.history.replaceState(window.history.state, '', `#${target.id}`);

            // Move the keyboard there too, as following the link normally would.
            if (!target.hasAttribute('tabindex')) {
                target.setAttribute('tabindex', '-1');
            }
            target.focus({ preventScroll: true });
        }

        document.addEventListener('click', onClick);
        return () => document.removeEventListener('click', onClick);
    }, []);
}

/** The GP mark, the same image as the favicon. It sits beside the name, so it has no alt text of its own. */
export function LogoMark() {
    return <img src="/images/logo.png" alt="" width={30} height={30} className="size-[30px] shrink-0" />;
}

/** On the home page the links scroll to its sections; elsewhere they go back to them. */
export function SiteHeader({ profile, onHome = false }: { profile: Contact; onHome?: boolean }) {
    const section = (id: string) => (onHome ? `#${id}` : `/#${id}`);
    const linkClass = 'py-3 hover:underline hover:underline-offset-4';
    const mark = (
        <>
            <LogoMark />
            gpadaka
        </>
    );

    return (
        <header className="border-b border-line">
            <div className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-3 px-6 py-3.5 sm:px-8">
                {onHome ? (
                    <a href="#top" className="flex items-center gap-2.5 py-2 text-[17px] font-semibold">
                        {mark}
                    </a>
                ) : (
                    <Link href="/" className="flex items-center gap-2.5 py-2 text-[17px] font-semibold">
                        {mark}
                    </Link>
                )}
                <nav aria-label="Main" className="flex flex-wrap items-center gap-x-7 text-[15px]">
                    {onHome ? (
                        <>
                            <a href={section('about')} className={linkClass}>
                                About
                            </a>
                            <a href={section('projects')} className={linkClass}>
                                Projects
                            </a>
                        </>
                    ) : (
                        <>
                            <Link href={section('about')} className={linkClass}>
                                About
                            </Link>
                            <Link href={section('projects')} className={linkClass}>
                                Projects
                            </Link>
                        </>
                    )}
                    <a href="#contact" className={linkClass}>
                        Contact
                    </a>
                    {profile.cv_available ? (
                        <Link
                            href="/cv"
                            className="bg-accent-soft px-[18px] py-3 font-medium text-accent hover:bg-accent hover:text-white"
                        >
                            Résumé
                        </Link>
                    ) : (
                        <a
                            href={profile.resume_url ?? profile.linkedin_url}
                            className="bg-accent-soft px-[18px] py-3 font-medium text-accent hover:bg-accent hover:text-white"
                        >
                            Résumé
                        </a>
                    )}
                </nav>
            </div>
        </header>
    );
}

export function SiteFooter({ profile, label }: { profile: Contact; label: string }) {
    return (
        <footer id="contact" className="bg-night text-[#f4f4f4]">
            <div className="mx-auto flex max-w-6xl flex-col gap-8 px-6 pt-24 pb-10 sm:px-8">
                <p className="font-mono text-[13px] tracking-[0.08em] text-[#999] uppercase">{label}</p>
                <h2 className="max-w-[820px] text-[44px] leading-[1.02] font-bold tracking-[-0.035em] sm:text-[64px]">
                    Have something to build? Let&apos;s talk.
                </h2>
                <a
                    href={`mailto:${profile.email}`}
                    onClick={() => track('contact', { method: 'email' })}
                    className="flex items-center gap-3 self-start bg-white px-[22px] py-4 text-lg font-medium text-ink hover:bg-accent hover:text-white"
                >
                    {profile.email}
                    <span aria-hidden="true">→</span>
                </a>
                <div className="mt-14 flex flex-wrap justify-between gap-3 border-t border-night-line pt-6">
                    <span className="font-mono text-xs text-[#999]">© 2026 {profile.name} · South Jakarta</span>
                    <div className="flex gap-6 text-sm">
                        <a
                            href={profile.github_url}
                            onClick={() => track('contact', { method: 'github' })}
                            className="hover:underline hover:underline-offset-4"
                        >
                            GitHub
                        </a>
                        <a
                            href={profile.linkedin_url}
                            onClick={() => track('contact', { method: 'linkedin' })}
                            className="hover:underline hover:underline-offset-4"
                        >
                            LinkedIn
                        </a>
                        <a href="#top" className="hover:underline hover:underline-offset-4">
                            Back to top ↑
                        </a>
                    </div>
                </div>
            </div>
        </footer>
    );
}
