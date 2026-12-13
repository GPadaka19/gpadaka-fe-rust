import { DeleteButton, EditLink, EmptyState, PageHeader, TonalLink, formatMonth } from '../../components/admin';
import AdminLayout from '../../layouts/AdminLayout';
import type { Achievement } from '../../types/portfolio';

export default function Achievements({ achievements }: { achievements: Achievement[] }) {
    return (
        <>
            <PageHeader
                title="Achievements"
                description="Shown newest first."
                action={<TonalLink href="/admin/achievements/create">Add achievement</TonalLink>}
            />

            {achievements.length === 0 ? (
                <EmptyState>No achievements yet.</EmptyState>
            ) : (
                <ul className="flex flex-col border-t border-line">
                    {achievements.map((achievement) => (
                        <li
                            key={achievement.id}
                            className="flex flex-wrap items-center justify-between gap-x-6 gap-y-2 border-b border-line py-4"
                        >
                            <div className="flex min-w-0 items-baseline gap-4">
                                <span className="w-[72px] shrink-0 font-mono text-[13px] text-subtle">
                                    {formatMonth(achievement.achieved_on)}
                                </span>
                                <span className="font-medium">{achievement.title}</span>
                            </div>
                            <div className="flex items-center">
                                <EditLink href={`/admin/achievements/${achievement.id}/edit`} />
                                <DeleteButton url={`/admin/achievements/${achievement.id}`} name={achievement.title} />
                            </div>
                        </li>
                    ))}
                </ul>
            )}
        </>
    );
}

Achievements.layout = AdminLayout;
