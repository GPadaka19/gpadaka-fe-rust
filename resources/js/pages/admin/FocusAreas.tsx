import { DeleteButton, EditLink, EmptyState, PageHeader, TonalLink } from '../../components/admin';
import AdminLayout from '../../layouts/AdminLayout';
import type { FocusArea } from '../../types/portfolio';

export default function FocusAreas({ focus_areas }: { focus_areas: FocusArea[] }) {
    return (
        <>
            <PageHeader
                title="Focus areas"
                description="The cards in the about section, by position."
                action={<TonalLink href="/admin/focus-areas/create">Add focus area</TonalLink>}
            />

            {focus_areas.length === 0 ? (
                <EmptyState>No focus areas yet.</EmptyState>
            ) : (
                <ul className="flex flex-col border-t border-line">
                    {focus_areas.map((focusArea) => (
                        <li
                            key={focusArea.id}
                            className="flex flex-wrap items-center justify-between gap-x-6 gap-y-2 border-b border-line py-4"
                        >
                            <div className="flex min-w-0 flex-col gap-1">
                                <span className="font-semibold">{focusArea.title}</span>
                                <span className="text-[15px] text-muted">{focusArea.description}</span>
                            </div>
                            <div className="flex items-center">
                                <EditLink href={`/admin/focus-areas/${focusArea.id}/edit`} />
                                <DeleteButton url={`/admin/focus-areas/${focusArea.id}`} name={focusArea.title} />
                            </div>
                        </li>
                    ))}
                </ul>
            )}
        </>
    );
}

FocusAreas.layout = AdminLayout;
