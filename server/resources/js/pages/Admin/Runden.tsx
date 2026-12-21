import { router } from '@inertiajs/react';
import { useState } from 'react';
import AdminLayout from '../../components/AdminLayout';

interface Row {
    id: number;
    number: number;
    state: string;
    participants: number;
}

interface Props {
    rounds: Row[];
    current: number;
    closable: boolean;
    pace: string;
}

type Asked = 'close' | 'next' | null;

const BUTTON = 'rounded bg-[#c9a227] px-3 py-1 text-[#0b0d12]';

/** The rounds of the line, „Runde abschließen“ and „Neue Runde“ with a confirmation each. */
export default function Runden({ rounds, current, closable, pace }: Props) {
    const [asked, setAsked] = useState<Asked>(null);
    const [chosen, setChosen] = useState(pace);
    const send = (url: string) => {
        router.post(url, {}, { onFinish: () => setAsked(null) });
    };
    return (
        <AdminLayout title="Runden">
            <div className="flex gap-2">
                {closable && (
                    <button type="button" className={BUTTON} onClick={() => setAsked('close')}>
                        Runde abschließen
                    </button>
                )}
                <button type="button" className={BUTTON} onClick={() => setAsked('next')}>
                    Neue Runde
                </button>
            </div>
            <form
                className="mt-4 flex items-center gap-2"
                onSubmit={(event) => {
                    event.preventDefault();
                    router.post('/admin/runden/tempo', { pace: chosen });
                }}
            >
                <label htmlFor="tempo">Tempo der Regie</label>
                <select id="tempo" value={chosen} onChange={(event) => setChosen(event.target.value)}>
                    <option value="calm">ruhig</option>
                    <option value="steady">stetig</option>
                    <option value="harsh">hart</option>
                </select>
                <button type="submit" className={BUTTON}>
                    Tempo speichern
                </button>
            </form>
            {asked === 'close' && (
                <section className="mt-4 rounded border border-[#c9a227]/40 p-4" aria-label="Bestätigen">
                    <p>
                        Runde {current} wird archiviert: der Stand jedes Spielers wird festgehalten, die Spieler sehen
                        ihren Runden-Rewind. Das Spiel läuft in dieser Runde weiter, bis du eine neue Runde beginnst.
                    </p>
                    <div className="mt-2 flex gap-2">
                        <button type="button" className={BUTTON} onClick={() => send('/admin/runden/abschliessen')}>
                            Abschließen bestätigen
                        </button>
                        <button type="button" className="underline" onClick={() => setAsked(null)}>
                            Abbrechen
                        </button>
                    </div>
                </section>
            )}
            {asked === 'next' && (
                <section className="mt-4 rounded border border-[#c9a227]/40 p-4" aria-label="Bestätigen">
                    <p>
                        Runde {current} wird abgeschlossen, falls sie noch läuft, und Runde {current + 1} beginnt mit
                        den Zahlen, wie sie jetzt stehen. Alle Konten wechseln in die neue Runde und treten neu bei.
                    </p>
                    <div className="mt-2 flex gap-2">
                        <button type="button" className={BUTTON} onClick={() => send('/admin/runden/neu')}>
                            Neue Runde bestätigen
                        </button>
                        <button type="button" className="underline" onClick={() => setAsked(null)}>
                            Abbrechen
                        </button>
                    </div>
                </section>
            )}
            <table className="mt-6 w-full text-left">
                <thead>
                    <tr>
                        <th>Runde</th>
                        <th>Stand</th>
                        <th>Teilnehmer</th>
                    </tr>
                </thead>
                <tbody>
                    {rounds.map((round) => (
                        <tr key={round.id} className="border-t border-[#c9a227]/20">
                            <td className="pr-4">Runde {round.number}</td>
                            <td className="pr-4">{round.state}</td>
                            <td>{round.participants}</td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </AdminLayout>
    );
}
