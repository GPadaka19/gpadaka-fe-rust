import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { SharedProps } from '../types/portfolio';

const navigation = [
    { href: '/admin', label: 'Dashboard', exact: true },
    { href: '/admin/profile/edit', label: 'Profile', exact: false },
    { href: '/admin/experiences', label: 'Experience', exact: false },
    { href: '/admin/projects', label: 'Projects', exact: false },
    { href: '/admin/achievements', label: 'Achievements', exact: false },
    { href: '/admin/focus-areas', label: 'Focus areas', exact: false },
    { href: '/admin/cv', label: 'CV', exact: false },
];

export default function AdminLayout({ children }: { children: ReactNode }) {
    const page = usePage<SharedProps>();
    const { toast } = page.flash;
    const path = page.url.split('?')[0];

    return (
        <div className="min-h-screen bg-white">
            <header className="border-b border-line">
                <div className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-3 px-6 py-3 sm:px-8">
                    <Link href="/admin" className="flex items-center gap-2.5 py-2 font-semibold">
                        <span className="flex size-[30px] items-center justify-center bg-accent font-mono text-[13px] font-medium text-white">
                            gp
                        </span>
                        Admin
                    </Link>
                    <div className="flex flex-wrap items-center gap-x-5 text-sm">
                        {page.props.user && <span className="text-subtle">{page.props.user.email}</span>}
                        <a href="/" className="py-3 hover:underline hover:underline-offset-4">
                            View site ↗
                        </a>
                        <Link
                            href="/admin/logout"
                            method="post"
                            as="button"
                            className="cursor-pointer py-3 font-medium hover:underline hover:underline-offset-4"
                        >
                            Log out
                        </Link>
                    </div>
                </div>
            </header>

            <div className="mx-auto flex max-w-6xl flex-col gap-10 px-6 py-10 sm:px-8 lg:flex-row">
                <nav aria-label="Admin" className="lg:w-52 lg:shrink-0">
                    <ul className="flex flex-wrap gap-1 lg:flex-col">
                        {navigation.map((item) => {
                            const isActive = item.exact
                                ? path === item.href
                                : path.startsWith(item.href.replace('/edit', ''));
                            return (
                                <li key={item.href}>
                                    <Link
                                        href={item.href}
                                        aria-current={isActive ? 'page' : undefined}
                                        className={`flex min-h-11 items-center px-3.5 text-[15px] ${
                                            isActive
                                                ? 'bg-accent-soft font-medium text-accent'
                                                : 'text-muted hover:bg-surface hover:text-ink'
                                        }`}
                                    >
                                        {item.label}
                                    </Link>
                                </li>
                            );
                        })}
                    </ul>
                </nav>

                <main className="min-w-0 flex-1">
                    {typeof toast === 'string' && (
                        <p
                            role="status"
                            className="mb-6 border-l-0 bg-accent-soft px-4 py-3 text-[15px] font-medium text-accent"
                        >
                            {toast}
                        </p>
                    )}
                    {children}
                </main>
            </div>
        </div>
    );
}
