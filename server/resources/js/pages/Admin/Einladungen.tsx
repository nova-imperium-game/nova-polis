import { router, useForm } from '@inertiajs/react';
import AdminLayout from '../../components/AdminLayout';

interface Invitation {
    id: number;
    name: string;
    email: string;
    state: 'offen' | 'abgelaufen' | 'aktiv';
    second_factor: boolean;
    seat: number | null;
    role: string;
}

/** The roles an invitation can give (#168): a game master never plays. */
const ROLES = [
    { value: 'spieler', label: 'Spieler' },
    { value: 'gm', label: 'Spielleitung (GM)' },
];

const STATES: Record<Invitation['state'], string> = {
    offen: 'Link verschickt',
    abgelaufen: 'Link abgelaufen',
    aktiv: 'Passwort gesetzt',
};

export default function Einladungen({ invitations, signup_open }: { invitations: Invitation[]; signup_open: boolean }) {
    const form = useForm({ name: '', email: '', role: 'spieler' });
    return (
        <AdminLayout title="Einladungen">
            <section aria-label="Registrierung" className="flex items-center gap-4">
                <p>Selbstregistrierung: {signup_open ? 'offen' : 'nur Einladung'}</p>
                <button
                    type="button"
                    className="rounded border border-[#c9a227]/40 px-3 py-1"
                    onClick={() =>
                        router.post('/admin/einladungen/registrierung', {
                            open: signup_open ? '0' : '1',
                        })
                    }
                >
                    {signup_open ? 'Nur noch Einladung' : 'Selbstregistrierung öffnen'}
                </button>
            </section>
            <form
                className="mt-4 flex flex-wrap items-center gap-2"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/admin/einladungen', { onSuccess: () => form.reset() });
                }}
            >
                <label className="flex items-center gap-2">
                    Name des Spielers
                    <input
                        className="rounded border border-[#c9a227]/40 bg-transparent px-2"
                        value={form.data.name}
                        onChange={(event) => form.setData('name', event.target.value)}
                    />
                </label>
                <label className="flex items-center gap-2">
                    E-Mail-Adresse
                    <input
                        type="email"
                        className="rounded border border-[#c9a227]/40 bg-transparent px-2"
                        value={form.data.email}
                        onChange={(event) => form.setData('email', event.target.value)}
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
                {form.errors.email && (
                    <span role="alert" className="text-[#e07a5f]">
                        {form.errors.email}
                    </span>
                )}
            </form>
            <table className="mt-4 w-full text-left">
                <thead>
                    <tr>
                        <th>Name</th>
                        <th>E-Mail</th>
                        <th>Stand</th>
                        <th>Zweiter Faktor</th>
                        <th>Aktion</th>
                    </tr>
                </thead>
                <tbody>
                    {invitations.map((invitation) => (
                        <tr key={invitation.id} className="border-t border-[#c9a227]/20">
                            <td className="pr-4">{invitation.name}</td>
                            <td className="pr-4">{invitation.email}</td>
                            <td className="pr-4">
                                {STATES[invitation.state]}
                                {invitation.role === 'gm'
                                    ? ', Spielleitung, ohne Reich'
                                    : invitation.seat === null
                                      ? ''
                                      : `, Spieler ${invitation.seat}`}
                            </td>
                            <td className="pr-4">{invitation.second_factor ? 'eingerichtet' : 'keiner'}</td>
                            <td className="flex gap-3">
                                {invitation.state !== 'aktiv' && (
                                    <button
                                        type="button"
                                        className="underline"
                                        onClick={() => router.post(`/admin/einladungen/${invitation.id}/neu-senden`)}
                                    >
                                        Neu senden
                                    </button>
                                )}
                                {invitation.second_factor && (
                                    <button
                                        type="button"
                                        className="underline"
                                        onClick={() =>
                                            router.post(
                                                `/admin/einladungen/${invitation.id}/zweiter-faktor-zuruecksetzen`,
                                            )
                                        }
                                    >
                                        Zweiten Faktor zurücksetzen
                                    </button>
                                )}
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </AdminLayout>
    );
}
