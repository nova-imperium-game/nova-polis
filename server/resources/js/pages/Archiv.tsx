import { Link } from '@inertiajs/react';

interface Row {
    id: number;
    number: number;
    state: string;
    running: boolean;
    rewind: boolean;
}

/** The archive of the player's rounds: a Rewind for each finished round they took part in. */
export default function Archiv({ rounds }: { rounds: Row[] }) {
    return (
        <main className="min-h-screen bg-[#0b0d12] p-8 text-[#e8e4d8]">
            <h1 className="text-3xl">Rundenarchiv</h1>
            <nav className="mt-2" aria-label="Archiv">
                <Link href="/" className="underline">
                    Zurück zum Spiel
                </Link>
            </nav>
            <table className="mt-6 w-full text-left">
                <thead>
                    <tr>
                        <th>Runde</th>
                        <th>Stand</th>
                        <th>Runden-Rewind</th>
                    </tr>
                </thead>
                <tbody>
                    {rounds.map((round) => (
                        <tr key={round.id} className="border-t border-[#c9a227]/20">
                            <td className="pr-4">Runde {round.number}</td>
                            <td className="pr-4">{round.state}</td>
                            <td>
                                {round.running && 'Nach Rundenende verfügbar'}
                                {round.rewind && (
                                    <Link
                                        as="button"
                                        href={`/archiv/${round.id}`}
                                        className="rounded bg-[#c9a227] px-3 py-1 text-[#0b0d12]"
                                    >
                                        Rewind ansehen
                                    </Link>
                                )}
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </main>
    );
}
