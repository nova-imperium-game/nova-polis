// The table of the realms on the GM surface (#168).
import { Link, router } from '@inertiajs/react';
import GmLayout from '../../components/GmLayout';

interface Realm {
    seat: number;
    name: string;
    worlds: number;
    adamant: number;
    ore: number;
    told: number;
}

export default function Reiche({ realms, admin }: { realms: Realm[]; admin: boolean }) {
    return (
        <GmLayout title="Reiche" admin={admin}>
            <table className="w-full text-left">
                <thead>
                    <tr>
                        <th>Sitz</th>
                        <th>Reich</th>
                        <th>Welten</th>
                        <th>Adamant</th>
                        <th>Erz</th>
                        <th>Hinweise</th>
                        <th />
                    </tr>
                </thead>
                <tbody>
                    {realms.map((realm) => (
                        <tr key={realm.seat} className="border-t border-[#c9a227]/20">
                            <td className="pr-4">{realm.seat}</td>
                            <td className="pr-4">
                                <Link href={`/gm/reiche/${realm.seat}`} className="underline">
                                    {realm.name}
                                </Link>
                            </td>
                            <td className="pr-4">{realm.worlds}</td>
                            <td className="pr-4">{realm.adamant}</td>
                            <td className="pr-4">{realm.ore}</td>
                            <td className="pr-4">{realm.told}</td>
                            <td>
                                <button
                                    type="button"
                                    className="btn-small"
                                    onClick={() => router.post('/gm/ansehen', { seat: realm.seat })}
                                >
                                    Spieleransicht
                                </button>
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>
            {realms.length === 0 && <p>Noch kein Reich in dieser Runde.</p>}
        </GmLayout>
    );
}
