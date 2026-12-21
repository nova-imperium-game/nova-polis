import { Link, router, useForm, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { MapSlot } from '../map/MapSlot';
import type { Chart } from '../map/scene';
import { useRound } from '../realtime';
import type { Notice } from '../shell/notices';
import type { MenuState, NextStep } from '../shell/stages';
import { Shell } from '../shell/Shell';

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
    notices?: Notice[];
    chart?: Chart;
    /** For a game master (#168): the realm it looks at, read-only. */
    master?: { viewing: { seat: number; name: string } | null } | null;
    menu?: MenuState | null;
    step?: NextStep | null;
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

function HomeWorld({ home, running, readOnly }: { home: Home; running: boolean; readOnly: boolean }) {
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
                disabled={readOnly || form.processing || !home.mine_slot_free}
                onClick={() => form.post('/bauten')}
            >
                Mine bauen ({home.mine_cost} Erz)
            </button>
            {!home.mine_slot_free && <p>Kein Bauplatz mehr frei.</p>}
        </section>
    );
}

const NO_NOTICES: Notice[] = [];

/** The bar of a game master who looks at a realm as its player sees it. */
function MasterBar({ name }: { name: string }) {
    return (
        <p role="status" className="mt-4 border border-[#e07a5f]/60 p-2">
            Ansicht als {name} (Spielleitung, nur ansehen){' '}
            <Link href="/gm/reiche" className="underline">
                Zur Spielleitung
            </Link>{' '}
            <button type="button" className="btn-small" onClick={() => router.post('/gm/ansehen', { seat: 0 })}>
                Ansicht beenden
            </button>
        </p>
    );
}

export default function Spiel({
    systems,
    round,
    player,
    home,
    feed,
    clock,
    notices,
    chart,
    menu,
    step,
    master,
}: Props) {
    const built = systems.filter((system) => system.built).length;
    const refusal = usePage().flash.refusal;
    useRound(round, ['player', 'home', 'feed', 'clock', 'notices', 'menu', 'step']);
    const header = (
        <>
            <h1 className="text-3xl">Nova Polis</h1>
            {round ? (
                <nav aria-label="Spiel">
                    {menu?.header.archive !== false && (
                        <Link href="/archiv" className="underline">
                            Rundenarchiv
                        </Link>
                    )}
                </nav>
            ) : (
                <nav aria-label="Konto">
                    <Link href="/anmelden" className="underline">
                        Anmelden
                    </Link>
                </nav>
            )}
            <p>
                Gebaut: {built} von {systems.length} Systemen.
            </p>
            {clock && (
                <p>
                    Spielzeit {clock.time}
                    {clock.running ? '' : ' (die Spieluhr steht)'}
                </p>
            )}
        </>
    );
    if (!player) {
        return (
            <main className="min-h-screen bg-[#0b0d12] p-8 text-[#e8e4d8]">
                {header}
                {round && <JoinForm />}
            </main>
        );
    }
    return (
        <main className="min-h-screen bg-[#0b0d12] p-8 text-[#e8e4d8]">
            <Shell
                notices={notices ?? NO_NOTICES}
                menu={menu}
                step={step}
                header={header}
                map={chart && menu?.header.map !== false && <MapSlot chart={chart} />}
                readOnly={Boolean(master)}
            >
                {master && <MasterBar name={player.name} />}
                {typeof refusal === 'string' && (
                    <p role="alert" className="mt-4 text-[#e07a5f]">
                        {refusal}
                    </p>
                )}
                <p className="mt-6 text-xl">Willkommen, {player.name}</p>
                {home && menu?.header.home !== false && (
                    <HomeWorld home={home} running={clock?.running ?? false} readOnly={Boolean(master)} />
                )}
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
            </Shell>
        </main>
    );
}
