import { Link } from '@inertiajs/react';

import { PageHeader } from '../../components/admin';
import AdminLayout from '../../layouts/AdminLayout';
import type { Profile } from '../../types/portfolio';

interface Props {
    profile: Profile;
    counts: { experiences: number; projects: number; achievements: number; focus_areas: number };
}

export default function Dashboard({ profile, counts }: Props) {
    const sections = [
        { href: '/admin/experiences', label: 'Experience', count: counts.experiences },
        { href: '/admin/projects', label: 'Projects', count: counts.projects },
        { href: '/admin/achievements', label: 'Achievements', count: counts.achievements },
        { href: '/admin/focus-areas', label: 'Focus areas', count: counts.focus_areas },
    ];

    return (
        <>
            <PageHeader title="Dashboard" description="Everything on gpadaka.com comes from here." />

            <Link
                href="/admin/profile/edit"
                className="group mb-6 flex flex-wrap items-center justify-between gap-4 bg-accent-soft p-6 hover:bg-accent"
            >
                <span className="flex flex-col gap-1">
                    <span className="font-mono text-xs tracking-[0.04em] text-accent uppercase group-hover:text-white">
                        Profile
                    </span>
                    <span className="text-lg font-semibold group-hover:text-white">
                        {profile.name} · {profile.role}
                    </span>
                    <span className="text-[15px] text-muted group-hover:text-white/85">{profile.tagline}</span>
                </span>
                <span className="font-medium text-accent group-hover:text-white">Edit →</span>
            </Link>

            <ul className="grid gap-px bg-line sm:grid-cols-2">
                {sections.map((section) => (
                    <li key={section.href} className="bg-white">
                        <Link
                            href={section.href}
                            className="flex items-baseline justify-between gap-4 p-6 hover:bg-surface"
                        >
                            <span className="font-medium">{section.label}</span>
                            <span className="font-mono text-3xl font-medium tracking-[-0.04em] text-accent">
                                {section.count}
                            </span>
                        </Link>
                    </li>
                ))}
            </ul>
        </>
    );
}

Dashboard.layout = AdminLayout;
