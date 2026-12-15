import { Link } from '@inertiajs/react';
import { useState } from 'react';
import type { MouseEvent } from 'react';

import { Lightbox, opensInLightbox } from '../components/lightbox';
import { ArrowUpRightIcon, SectionHeading, SiteFooter, SiteHeader, Tags } from '../components/site';
import type { ProjectPage } from '../types/portfolio';

export default function Project({ profile, project, previous, next }: ProjectPage) {
    const [shown, setShown] = useState<number | null>(null);
    const slides = [
        ...(project.image ? [{ src: project.image, alt: `Screenshot of ${project.name}` }] : []),
        ...project.gallery.map((src, index) => ({ src, alt: `Screenshot ${index + 1} of ${project.name}` })),
    ];
    const galleryStart = project.image ? 1 : 0;

    function show(index: number) {
        return (event: MouseEvent) => {
            if (opensInLightbox(event)) {
                event.preventDefault();
                setShown(index);
            }
        };
    }

    return (
        <>
            <a
                href="#overview"
                className="sr-only focus:not-sr-only focus:absolute focus:top-3 focus:left-3 focus:bg-accent focus:px-4 focus:py-3 focus:text-white"
            >
                Skip to content
            </a>

            <SiteHeader profile={profile} />

            <main
                id="top"
                className="mx-auto flex max-w-6xl flex-col gap-12 px-6 pt-12 pb-24 sm:px-8 lg:flex-row lg:gap-16 lg:pt-[72px]"
            >
                <aside className="flex flex-col gap-6 lg:sticky lg:top-12 lg:w-[340px] lg:shrink-0 lg:self-start">
                    <Link
                        href="/#projects"
                        className="self-start py-2 font-mono text-[13px] text-subtle hover:text-accent"
                    >
                        ← All projects
                    </Link>
                    <h1 className="text-[44px] leading-[1.02] font-bold tracking-[-0.035em] sm:text-[52px]">
                        {project.name}
                    </h1>
                    <p className="text-lg leading-relaxed text-muted">{project.summary}</p>
                    <Tags items={project.tags} />
                    {(project.url || project.repo_url) && (
                        <div className="mt-2 flex flex-wrap gap-2">
                            {project.url && (
                                <a
                                    href={project.url}
                                    className="inline-flex min-h-11 items-center gap-1.5 bg-accent px-5 font-medium text-white hover:bg-[#153cb3]"
                                >
                                    Visit the site
                                    <ArrowUpRightIcon />
                                </a>
                            )}
                            {project.repo_url && (
                                <a
                                    href={project.repo_url}
                                    className="inline-flex min-h-11 items-center gap-1.5 bg-accent-soft px-5 font-medium text-accent hover:bg-accent hover:text-white"
                                >
                                    Source code
                                    <ArrowUpRightIcon />
                                </a>
                            )}
                        </div>
                    )}
                </aside>

                <div id="overview" className="flex min-w-0 flex-1 scroll-mt-12 flex-col gap-16">
                    {project.image ? (
                        <a
                            href={project.image}
                            onClick={show(0)}
                            aria-label={`Open the screenshot of ${project.name} full size`}
                        >
                            <img
                                src={project.image}
                                alt={`Screenshot of ${project.name}`}
                                width={1710}
                                height={1112}
                                className="h-auto w-full border border-line bg-surface"
                            />
                        </a>
                    ) : (
                        <div
                            aria-hidden="true"
                            className="flex aspect-[1710/1112] w-full items-center justify-center bg-surface font-mono text-5xl text-subtle"
                        >
                            {project.name.slice(0, 2).toLowerCase()}
                        </div>
                    )}

                    {project.description_html && (
                        <section>
                            <SectionHeading number="01">Overview</SectionHeading>
                            {/* Rendered from Markdown on the server, which escapes any raw HTML (Project::description_html). */}
                            <div
                                className="prose-body"
                                dangerouslySetInnerHTML={{ __html: project.description_html }}
                            />
                        </section>
                    )}

                    {project.gallery.length > 0 && (
                        <section>
                            <SectionHeading number={project.description_html ? '02' : '01'}>Screenshots</SectionHeading>
                            <ul className="grid gap-4 sm:grid-cols-2">
                                {project.gallery.map((screenshot, index) => (
                                    <li key={screenshot}>
                                        <a
                                            href={screenshot}
                                            onClick={show(galleryStart + index)}
                                            aria-label={`Open screenshot ${index + 1} of ${project.name} full size`}
                                        >
                                            <img
                                                src={screenshot}
                                                alt={`Screenshot ${index + 1} of ${project.name}`}
                                                width={1710}
                                                height={1112}
                                                loading="lazy"
                                                className="h-auto w-full border border-line bg-surface"
                                            />
                                        </a>
                                    </li>
                                ))}
                            </ul>
                        </section>
                    )}

                    {(previous || next) && (
                        <nav
                            aria-label="More projects"
                            className="grid gap-px border-y border-line bg-line sm:grid-cols-2"
                        >
                            {previous ? (
                                <Link
                                    href={`/projects/${previous.slug}`}
                                    className="group flex flex-col gap-1.5 bg-white p-6 hover:bg-surface"
                                >
                                    <span className="font-mono text-xs text-subtle">← Previous project</span>
                                    <span className="font-semibold group-hover:text-accent">{previous.name}</span>
                                </Link>
                            ) : (
                                <span aria-hidden="true" className="hidden bg-white sm:block" />
                            )}
                            {next && (
                                <Link
                                    href={`/projects/${next.slug}`}
                                    className="group flex flex-col gap-1.5 bg-white p-6 hover:bg-surface sm:items-end sm:text-right"
                                >
                                    <span className="font-mono text-xs text-subtle">Next project →</span>
                                    <span className="font-semibold group-hover:text-accent">{next.name}</span>
                                </Link>
                            )}
                        </nav>
                    )}
                </div>
            </main>

            <SiteFooter profile={profile} label="Contact" />

            <Lightbox slides={slides} index={shown} onIndexChange={setShown} label={`Screenshots of ${project.name}`} />
        </>
    );
}
