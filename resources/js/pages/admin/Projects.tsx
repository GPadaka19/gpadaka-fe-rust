import { DeleteButton, EditLink, EmptyState, PageHeader, TonalLink } from '../../components/admin';
import AdminLayout from '../../layouts/AdminLayout';
import type { Project } from '../../types/portfolio';

export default function Projects({ projects }: { projects: Project[] }) {
    return (
        <>
            <PageHeader
                title="Projects"
                description="Shown by position, lowest first."
                action={<TonalLink href="/admin/projects/create">Add project</TonalLink>}
            />

            {projects.length === 0 ? (
                <EmptyState>No projects yet.</EmptyState>
            ) : (
                <ul className="flex flex-col border-t border-line">
                    {projects.map((project) => (
                        <li
                            key={project.id}
                            className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3 border-b border-line py-4"
                        >
                            <div className="flex min-w-0 items-center gap-4">
                                {project.image ? (
                                    <img
                                        src={project.image}
                                        alt=""
                                        className="aspect-[16/10] w-24 shrink-0 border border-line object-cover"
                                    />
                                ) : (
                                    <span aria-hidden="true" className="aspect-[16/10] w-24 shrink-0 bg-surface" />
                                )}
                                <div className="flex min-w-0 flex-col gap-1">
                                    <span className="font-semibold">{project.name}</span>
                                    <span className="font-mono text-[13px] text-subtle">
                                        #{project.position} · /{project.slug}
                                    </span>
                                </div>
                            </div>
                            <div className="flex items-center">
                                <EditLink href={`/admin/projects/${project.id}/edit`} />
                                <DeleteButton url={`/admin/projects/${project.id}`} name={project.name} />
                            </div>
                        </li>
                    ))}
                </ul>
            )}
        </>
    );
}

Projects.layout = AdminLayout;
