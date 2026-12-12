import { useForm, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import Karte from '../map/Karte';
import type { Body, Chart } from '../map/scene';
import { useRound } from '../realtime';

interface System {
    key: string;
    built: boolean;
}

interface Home {
    ore: number;
    mines: number;
    per_tick: number;
    tick_ms: number;
    next_tick_ms: number;
    mine_cost: number;
    mine_slot_free: boolean;
}

interface Props {
    systems: System[];
    round?: number;
    player?: { seat: number; name: string } | null;
    home?: Home | null;
    feed?: { key: number; text: string }[];
    clock?: { running: boolean; time: string };
    chart?: Chart;
}

const KINDS: Record<string, string> = { gal: 'Galaxie', sys: 'Sternsystem', planet: 'Welt' };

/** The detail window of what was picked on the map (the „#sel“ of the study).
 * Until the shell exists it stands here; the systems fill it per kind. */
function Auswahl({ body, onClose }: { body: Body; onClose: () => void }) {
    return (
        <section
            data-window="auswahl"
            aria-label={`Auswahl: ${body.object.name}`}
            className="mt-2 rounded border border-[#c9a227]/40 p-4"
        >
            <h2 className="text-xl">{body.object.name}</h2>
            <p>
                {KINDS[body.object.kind]} {body.object.path}
                {body.object.owned ? ' · deine Welt' : ''}
            </p>
            <button type="button" className="mt-2 min-h-11 rounded border border-[#c9a227]/40 px-3" onClick={onClose}>
                Schließen
            </button>
        </section>
    );
}

/** The ore of the home world, counted on by tick between two reloads. */
function useOre(home: Home | null | undefined, running: boolean): number {
    const [amount, setOre] = useState(home?.ore ?? 0);
    useEffect(() => {
        if (!home) return;
        setOre(home.ore);
        if (!running) return;
        let interval: ReturnType<typeof setInterval> | undefined;
        const grow = () => setOre((stock) => stock + home.per_tick);
        const first = setTimeout(
            () => {
                grow();
                interval = setInterval(grow, home.tick_ms);
            },
            Math.max(home.next_tick_ms, 0),
        );
        return () => {
            clearTimeout(first);
            if (interval) clearInterval(interval);
        };
    }, [home, running]);
    return amount;
}

function JoinForm() {
    const form = useForm({ name: '' });
    return (
        <form
            className="mt-6 flex gap-2"
            onSubmit={(event) => {
                event.preventDefault();
                form.post('/beitritt');
            }}
        >
            <label className="flex items-center gap-2">
                Name im Spiel
                <input
                    className="rounded border border-[#c9a227]/40 bg-transparent px-2 py-1"
                    value={form.data.name}
                    onChange={(event) => form.setData('name', event.target.value)}
                />
            </label>
            <button type="submit" className="rounded bg-[#c9a227] px-3 py-1 text-[#0b0d12]" disabled={form.processing}>
                Beitreten
            </button>
        </form>
    );
}

function HomeWorld({ home, running }: { home: Home; running: boolean }) {
    const stock = useOre(home, running);
    const form = useForm({ building: 'mine' });
    return (
        <section className="mt-6" aria-label="Heimatwelt">
            <h2 className="text-xl">Heimatwelt</h2>
            <dl className="mt-2 grid grid-cols-[max-content_1fr] gap-x-4">
                <dt>Erz</dt>
                <dd data-testid="erz">{stock}</dd>
                <dt>Minen</dt>
                <dd data-testid="minen">{home.mines}</dd>
                <dt>Förderung</dt>
                <dd>
                    {home.per_tick} Erz je Takt ({home.tick_ms} ms Spielzeit)
                </dd>
            </dl>
            <button
                type="button"
                className="mt-3 rounded bg-[#c9a227] px-3 py-1 text-[#0b0d12] disabled:opacity-50"
                disabled={form.processing || !home.mine_slot_free}
                onClick={() => form.post('/bauten')}
            >
                Mine bauen ({home.mine_cost} Erz)
            </button>
            {!home.mine_slot_free && <p>Kein Bauplatz mehr frei.</p>}
        </section>
    );
}

export default function Spiel({ systems, round, player, home, feed, clock, chart }: Props) {
    const [picked, setPicked] = useState<Body | null>(null);
    const built = systems.filter((system) => system.built).length;
    const refusal = usePage().flash.refusal;
    useRound(round, ['player', 'home', 'feed', 'clock']);
    return (
        <main className="min-h-screen bg-[#0b0d12] p-8 text-[#e8e4d8]">
            <h1 className="text-3xl">Nova Polis</h1>
            {chart && (
                <div className="mt-4 h-[70vh]">
                    <Karte
                        chart={chart}
                        selected={picked?.target ?? null}
                        onSelect={(_target, body) => setPicked(body)}
                    />
                </div>
            )}
            {picked && <Auswahl body={picked} onClose={() => setPicked(null)} />}
            <p className="mt-4">
                Gebaut: {built} von {systems.length} Systemen.
            </p>
            {clock && (
                <p className="mt-2">
                    Spielzeit {clock.time}
                    {clock.running ? '' : ' (die Spieluhr steht)'}
                </p>
            )}
            {typeof refusal === 'string' && (
                <p role="alert" className="mt-4 text-[#e07a5f]">
                    {refusal}
                </p>
            )}
            {round && !player && <JoinForm />}
            {player && <p className="mt-6 text-xl">Willkommen, {player.name}</p>}
            {home && <HomeWorld home={home} running={clock?.running ?? false} />}
            {feed && feed.length > 0 && (
                <section className="mt-6" aria-label="Meldungen">
                    <h2 className="text-xl">Meldungen</h2>
                    <ul className="mt-2">
                        {feed.map((line) => (
                            <li key={line.key}>{line.text}</li>
                        ))}
                    </ul>
                </section>
            )}
        </main>
    );
}
