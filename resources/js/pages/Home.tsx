import { useEffect, useState } from 'react';

import { ArrowUpRightIcon, GitHubIcon, LinkedInIcon, MailIcon, SectionHeading, Tags } from '../components/site';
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

export default function Home({ profile, focus, experiences, projects, achievements }: Portfolio) {
    const active = useActiveSection(sectionIds);

    return (
        <>
            <a
                href="#about"
                className="sr-only focus:not-sr-only focus:absolute focus:top-3 focus:left-3 focus:bg-accent focus:px-4 focus:py-3 focus:text-white"
            >
                Skip to content
            </a>

            <header className="border-b border-line">
                <div className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-3 px-6 py-3.5 sm:px-8">
                    <a href="#top" className="flex items-center gap-2.5 py-2 text-[17px] font-semibold">
                        <span className="flex size-[30px] items-center justify-center bg-accent font-mono text-[13px] font-medium text-white">
                            gp
                        </span>
                        gpadaka
                    </a>
                    <nav aria-label="Main" className="flex flex-wrap items-center gap-x-7 text-[15px]">
                        <a href="#about" className="py-3 hover:underline hover:underline-offset-4">
                            About
                        </a>
                        <a href="#projects" className="py-3 hover:underline hover:underline-offset-4">
                            Projects
                        </a>
                        <a href="#contact" className="py-3 hover:underline hover:underline-offset-4">
                            Contact
                        </a>
                        <a
                            href={profile.resume_url ?? profile.linkedin_url}
                            className="bg-accent-soft px-[18px] py-3 font-medium text-accent hover:bg-accent hover:text-white"
                        >
                            Résumé
                        </a>
                    </nav>
                </div>
            </header>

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

                    <div className="mt-2 flex gap-2">
                        <a
                            href={profile.github_url}
                            aria-label="GitHub"
                            className="flex size-11 items-center justify-center bg-surface hover:bg-surface-strong"
                        >
                            <GitHubIcon />
                        </a>
                        <a
                            href={profile.linkedin_url}
                            aria-label="LinkedIn"
                            className="flex size-11 items-center justify-center bg-surface hover:bg-surface-strong"
                        >
                            <LinkedInIcon />
                        </a>
                        <a
                            href={`mailto:${profile.email}`}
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
                                    className="group flex flex-col gap-4 p-6 transition-colors hover:bg-surface sm:flex-row sm:gap-7"
                                >
                                    {project.image ? (
                                        <img
                                            src={project.image}
                                            alt={`Screenshot of ${project.name}`}
                                            width={200}
                                            height={125}
                                            loading="lazy"
                                            className="aspect-[16/10] w-full border border-line bg-surface object-cover sm:w-[200px] sm:shrink-0"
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
                                            {project.url ? (
                                                <a
                                                    href={project.url}
                                                    className="inline-flex items-center gap-1 hover:underline hover:underline-offset-4"
                                                >
                                                    {project.name}
                                                    <ArrowUpRightIcon />
                                                </a>
                                            ) : (
                                                project.name
                                            )}
                                        </h3>
                                        <p className="text-[15px] leading-relaxed text-muted">{project.summary}</p>
                                        <Tags items={project.tags} />
                                        {project.repo_url && (
                                            <a
                                                href={project.repo_url}
                                                className="self-start py-1 font-mono text-xs text-subtle hover:text-accent"
                                            >
                                                Source on GitHub
                                            </a>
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

            <footer id="contact" className="bg-night text-[#f4f4f4]">
                <div className="mx-auto flex max-w-6xl flex-col gap-8 px-6 pt-24 pb-10 sm:px-8">
                    <p className="font-mono text-[13px] tracking-[0.08em] text-[#999] uppercase">05 / Contact</p>
                    <h2 className="max-w-[820px] text-[44px] leading-[1.02] font-bold tracking-[-0.035em] sm:text-[64px]">
                        Have something to build? Let&apos;s talk.
                    </h2>
                    <a
                        href={`mailto:${profile.email}`}
                        className="flex items-center gap-3 self-start bg-white px-[22px] py-4 text-lg font-medium text-ink hover:bg-accent hover:text-white"
                    >
                        {profile.email}
                        <span aria-hidden="true">→</span>
                    </a>
                    <div className="mt-14 flex flex-wrap justify-between gap-3 border-t border-night-line pt-6">
                        <span className="font-mono text-xs text-[#999]">© 2026 {profile.name} · Yogyakarta</span>
                        <div className="flex gap-6 text-sm">
                            <a href={profile.github_url} className="hover:underline hover:underline-offset-4">
                                GitHub
                            </a>
                            <a href={profile.linkedin_url} className="hover:underline hover:underline-offset-4">
                                LinkedIn
                            </a>
                            <a href="#top" className="hover:underline hover:underline-offset-4">
                                Back to top ↑
                            </a>
                        </div>
                    </div>
                </div>
            </footer>
        </>
    );
}
