import { useForm } from '@inertiajs/react';
import AdminLayout from '../../components/AdminLayout';

interface Invitation {
    id: number;
    name: string;
    link: string;
    seat: number | null;
    role: string;
}

/** The roles an invitation can give (#168): a game master never plays. */
const ROLES = [
    { value: 'spieler', label: 'Spieler' },
    { value: 'gm', label: 'Spielleitung (GM)' },
];

function state(invitation: Invitation): string {
    if (invitation.role === 'gm') return 'Spielleitung, ohne Reich';
    return invitation.seat === null ? 'noch nicht beigetreten' : `Spieler ${invitation.seat}`;
}

export default function Einladungen({ invitations }: { invitations: Invitation[] }) {
    const form = useForm({ name: '', role: 'spieler' });
    const origin = typeof window === 'undefined' ? '' : window.location.origin;
    return (
        <AdminLayout title="Einladungen">
            <form
                className="flex items-center gap-2"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/admin/einladungen', { onSuccess: () => form.reset() });
                }}
            >
                <label className="flex items-center gap-2">
                    Name
                    <input
                        className="rounded border border-[#c9a227]/40 bg-transparent px-2"
                        value={form.data.name}
                        onChange={(event) => form.setData('name', event.target.value)}
                    />
                </label>
                <label className="flex items-center gap-2">
                    Rolle
                    <select
                        className="rounded border border-[#c9a227]/40 bg-transparent px-2"
                        value={form.data.role}
                        onChange={(event) => form.setData('role', event.target.value)}
                    >
                        {ROLES.map((role) => (
                            <option key={role.value} value={role.value}>
                                {role.label}
                            </option>
                        ))}
                    </select>
                </label>
                <button
                    type="submit"
                    className="rounded bg-[#c9a227] px-3 py-1 text-[#0b0d12]"
                    disabled={form.processing}
                >
                    Einladen
                </button>
            </form>
            <table className="mt-4 w-full text-left">
                <thead>
                    <tr>
                        <th>Name</th>
                        <th>Anmeldelink</th>
                        <th>Stand</th>
                    </tr>
                </thead>
                <tbody>
                    {invitations.map((invitation) => (
                        <tr key={invitation.id} className="border-t border-[#c9a227]/20">
                            <td className="pr-4">{invitation.name}</td>
                            <td className="pr-4 font-mono text-sm">
                                <a href={invitation.link}>
                                    {origin}
                                    {invitation.link}
                                </a>
                            </td>
                            <td>{state(invitation)}</td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </AdminLayout>
    );
}
