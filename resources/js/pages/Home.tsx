import { Link } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { Lightbox, opensInLightbox } from '../components/lightbox';
import {
    ArrowUpRightIcon,
    CertificateIcon,
    DownloadIcon,
    GitHubIcon,
    LinkedInIcon,
    MailIcon,
    SectionHeading,
    SiteFooter,
    SiteHeader,
    Tags,
    useSmoothAnchors,
} from '../components/site';
import { track } from '../analytics';
import type { Portfolio } from '../types/portfolio';

const sections = [
    { id: 'about', label: 'About' },
    { id: 'experience', label: 'Experience' },
    { id: 'projects', label: 'Projects' },
    { id: 'achievements', label: 'Achievements' },
];

// Highlights the section nearest the top of the viewport. Starts on the first section so the server and
// the first client render agree.
function useActiveSection(ids: string[]) {
    const [active, setActive] = useState(ids[0]);

    useEffect(() => {
        const observer = new IntersectionObserver(
            (entries) => {
                const visible = entries.find((entry) => entry.isIntersecting);
                if (visible) {
                    setActive(visible.target.id);
                }
            },
            { rootMargin: '-20% 0px -70% 0px' },
        );

        for (const id of ids) {
            const element = document.getElementById(id);
            if (element) {
                observer.observe(element);
            }
        }

        return () => observer.disconnect();
    }, [ids]);

    return active;
}

const sectionIds = sections.map((section) => section.id);

// One link opens every certificate of an experience in the lightbox. Without JavaScript it opens the first one.
function Certificates({ experience }: { experience: Portfolio['experiences'][number] }) {
    const [shown, setShown] = useState<number | null>(null);
    const count = experience.certificates.length;
    const slides = experience.certificates.map((src, index) => ({
        src,
        alt: `Certificate ${index + 1} of ${count}, ${experience.role} at ${experience.organization}`,
    }));
    const label = count > 1 ? 'Certificates' : 'Certificate';

    return (
        <>
            <a
                href={experience.certificates[0]}
                onClick={(event) => {
                    if (opensInLightbox(event)) {
                        event.preventDefault();
                        setShown(0);
                    }
                }}
                aria-label={`${label}, ${experience.role}`}
                className="inline-flex items-center gap-1.5 self-start py-1.5 font-mono text-xs text-subtle hover:text-accent"
            >
                <CertificateIcon />
                {label}
            </a>
            <Lightbox
                slides={slides}
                index={shown}
                onIndexChange={setShown}
                label={`${label}, ${experience.role} at ${experience.organization}`}
            />
        </>
    );
}

export default function Home({ profile, focus, experiences, projects, achievements }: Portfolio) {
    const active = useActiveSection(sectionIds);
    useSmoothAnchors();

    return (
        <>
            <a
                href="#about"
                className="sr-only focus:not-sr-only focus:absolute focus:top-3 focus:left-3 focus:bg-accent focus:px-4 focus:py-3 focus:text-white"
            >
                Skip to content
            </a>

            <SiteHeader profile={profile} onHome />

            <main
                id="top"
                className="mx-auto flex max-w-6xl flex-col gap-16 px-6 pt-16 pb-24 sm:px-8 lg:flex-row lg:pt-[72px]"
            >
                <aside className="flex flex-col gap-6 lg:sticky lg:top-12 lg:w-[340px] lg:shrink-0 lg:self-start">
                    <p className="font-mono text-[13px] text-subtle">{profile.location}</p>
                    <h1 className="text-[52px] leading-none font-bold tracking-[-0.035em] sm:text-[60px]">
                        {profile.name}
                    </h1>
                    <p className="text-xl font-medium">{profile.role}</p>
                    <p className="max-w-[340px] leading-relaxed text-muted">{profile.tagline}</p>

                    <nav aria-label="Sections" className="mt-4 hidden flex-col lg:flex">
                        {sections.map((section) => {
                            const isActive = section.id === active;
                            return (
                                <a
                                    key={section.id}
                                    href={`#${section.id}`}
                                    aria-current={isActive ? 'true' : undefined}
                                    className={`group flex items-center gap-4 py-3 text-xs font-semibold tracking-[0.14em] uppercase ${
                                        isActive ? 'text-accent' : 'text-[#6b6b6b] hover:text-ink'
                                    }`}
                                >
                                    <span
                                        className={`transition-all duration-200 ${
                                            isActive
                                                ? 'h-0.5 w-16 bg-accent'
                                                : 'h-px w-8 bg-[#b5b5b5] group-hover:w-16 group-hover:bg-ink'
                                        }`}
                                    />
                                    {section.label}
                                </a>
                            );
                        })}
                    </nav>

                    <div className="mt-2 flex flex-wrap gap-2">
                        {profile.cv_available && (
                            <Link
                                href="/cv"
                                className="inline-flex h-11 items-center gap-2 bg-accent px-5 font-medium text-white hover:bg-[#153cb3]"
                            >
                                <DownloadIcon />
                                Download CV
                            </Link>
                        )}
                        <a
                            href={profile.github_url}
                            onClick={() => track('contact', { method: 'github' })}
                            aria-label="GitHub"
                            className="flex size-11 items-center justify-center bg-surface hover:bg-surface-strong"
                        >
                            <GitHubIcon />
                        </a>
                        <a
                            href={profile.linkedin_url}
                            onClick={() => track('contact', { method: 'linkedin' })}
                            aria-label="LinkedIn"
                            className="flex size-11 items-center justify-center bg-surface hover:bg-surface-strong"
                        >
                            <LinkedInIcon />
                        </a>
                        <a
                            href={`mailto:${profile.email}`}
                            onClick={() => track('contact', { method: 'email' })}
                            aria-label="Email"
                            className="flex size-11 items-center justify-center bg-surface hover:bg-surface-strong"
                        >
                            <MailIcon />
                        </a>
                    </div>
                </aside>

                <div className="flex min-w-0 flex-1 flex-col gap-[104px]">
                    <section id="about" className="scroll-mt-12">
                        <SectionHeading number="01">About</SectionHeading>
                        <div className="flex flex-col gap-6">
                            <p className="text-2xl leading-[1.45] tracking-[-0.015em]">{profile.about[0]}</p>
                            {profile.about.slice(1).map((paragraph) => (
                                <p key={paragraph} className="leading-[1.7] text-muted">
                                    {paragraph}
                                </p>
                            ))}
                            <ul className="mt-2 grid gap-0.5 sm:grid-cols-2">
                                {focus.map((item) => (
                                    <li key={item.id} className="flex flex-col gap-2 bg-surface p-[22px]">
                                        <span className="font-semibold">{item.title}</span>
                                        <span className="text-sm leading-[1.55] text-subtle">{item.description}</span>
                                    </li>
                                ))}
                            </ul>
                        </div>
                    </section>

                    <section id="experience" className="scroll-mt-12">
                        <SectionHeading number="02">Experience</SectionHeading>
                        <ol className="flex flex-col gap-2">
                            {experiences.map((experience) => (
                                <li
                                    key={experience.id}
                                    className="group flex flex-col gap-2 p-6 transition-colors hover:bg-surface sm:flex-row sm:gap-7"
                                >
                                    <p className="mt-1 font-mono text-xs text-subtle uppercase sm:w-[150px] sm:shrink-0">
                                        {experience.period}
                                    </p>
                                    <div className="flex min-w-0 flex-col gap-2.5">
                                        <h3 className="text-[17px] leading-snug font-semibold group-hover:text-accent">
                                            {experience.role} · {experience.organization}
                                        </h3>
                                        <p className="text-[15px] leading-relaxed text-muted">{experience.summary}</p>
                                        <Tags items={experience.tags} />
                                        {experience.certificates.length > 0 && <Certificates experience={experience} />}
                                    </div>
                                </li>
                            ))}
                        </ol>
                    </section>

                    <section id="projects" className="scroll-mt-12">
                        <SectionHeading number="03">Projects</SectionHeading>
                        <ul className="flex flex-col gap-2">
                            {projects.map((project) => (
                                <li
                                    key={project.id}
                                    className="group relative flex flex-col gap-4 p-6 transition-colors hover:bg-surface sm:flex-row sm:gap-7"
                                >
                                    {project.image ? (
                                        <img
                                            src={project.image}
                                            alt={`Screenshot of ${project.name}`}
                                            width={200}
                                            height={125}
                                            loading="lazy"
                                            className="aspect-[16/10] w-full border border-line bg-surface object-cover object-top sm:w-[200px] sm:shrink-0"
                                        />
                                    ) : (
                                        <div
                                            aria-hidden="true"
                                            className="flex aspect-[16/10] w-full items-center justify-center bg-surface font-mono text-2xl text-subtle sm:w-[200px] sm:shrink-0"
                                        >
                                            {project.name.slice(0, 2).toLowerCase()}
                                        </div>
                                    )}
                                    <div className="flex min-w-0 flex-col gap-2.5">
                                        <h3 className="text-[17px] font-semibold group-hover:text-accent">
                                            {/* The link's ::after covers the whole card, so the card is one big link... */}
                                            <Link
                                                href={`/projects/${project.slug}`}
                                                onClick={() =>
                                                    track('select_content', {
                                                        content_type: 'project',
                                                        content_id: project.slug,
                                                    })
                                                }
                                                className="after:absolute after:inset-0"
                                            >
                                                {project.name}
                                            </Link>
                                        </h3>
                                        <p className="text-[15px] leading-relaxed text-muted">{project.summary}</p>
                                        <Tags items={project.tags} />
                                        {(project.url || project.repo_url) && (
                                            // ...while these links sit above it.
                                            <div className="relative z-10 flex flex-wrap gap-x-5 self-start font-mono text-xs">
                                                {project.url && (
                                                    <a
                                                        href={project.url}
                                                        className="inline-flex items-center gap-1 py-1.5 text-subtle hover:text-accent"
                                                    >
                                                        Live site
                                                        <ArrowUpRightIcon width={14} height={14} />
                                                    </a>
                                                )}
                                                {project.repo_url && (
                                                    <a
                                                        href={project.repo_url}
                                                        className="inline-flex items-center gap-1 py-1.5 text-subtle hover:text-accent"
                                                    >
                                                        Source
                                                        <ArrowUpRightIcon width={14} height={14} />
                                                    </a>
                                                )}
                                            </div>
                                        )}
                                    </div>
                                </li>
                            ))}
                        </ul>
                    </section>

                    <section id="achievements" className="scroll-mt-12">
                        <SectionHeading number="04">Achievements</SectionHeading>
                        <ul className="border-b border-line">
                            {achievements.map((achievement) => (
                                <li
                                    key={achievement.id}
                                    className="flex flex-col gap-1 border-t border-line px-6 py-[18px] sm:flex-row sm:gap-7"
                                >
                                    <span className="pt-[3px] font-mono text-xs text-subtle uppercase sm:w-[150px] sm:shrink-0">
                                        {achievement.date}
                                    </span>
                                    <span>{achievement.title}</span>
                                </li>
                            ))}
                        </ul>
                    </section>
                </div>
            </main>

            <SiteFooter profile={profile} label="05 / Contact" />
        </>
    );
}
