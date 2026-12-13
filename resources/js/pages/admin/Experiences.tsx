import { DeleteButton, EditLink, EmptyState, PageHeader, TonalLink, formatMonth } from '../../components/admin';
import AdminLayout from '../../layouts/AdminLayout';
import type { Experience } from '../../types/portfolio';

export default function Experiences({ experiences }: { experiences: Experience[] }) {
    return (
        <>
            <PageHeader
                title="Experience"
                description="Shown newest first, by start date."
                action={<TonalLink href="/admin/experiences/create">Add experience</TonalLink>}
            />

            {experiences.length === 0 ? (
                <EmptyState>No experience yet.</EmptyState>
            ) : (
                <ul className="flex flex-col border-t border-line">
                    {experiences.map((experience) => (
                        <li
                            key={experience.id}
                            className="flex flex-wrap items-center justify-between gap-x-6 gap-y-2 border-b border-line py-4"
                        >
                            <div className="flex min-w-0 flex-col gap-1">
                                <span className="font-semibold">{experience.role}</span>
                                <span className="text-[15px] text-muted">
                                    {experience.organization} · {formatMonth(experience.started_on)} —{' '}
                                    {experience.ended_on ? formatMonth(experience.ended_on) : 'Now'}
                                </span>
                            </div>
                            <div className="flex items-center">
                                <EditLink href={`/admin/experiences/${experience.id}/edit`} />
                                <DeleteButton url={`/admin/experiences/${experience.id}`} name={experience.role} />
                            </div>
                        </li>
                    ))}
                </ul>
            )}
        </>
    );
}

Experiences.layout = AdminLayout;
