import { Link } from '@inertiajs/react';
import AdminLayout from '../../components/AdminLayout';
import LogTable, { type LogLine } from '../../components/admin/LogTable';

interface Tiles {
    players: number;
    active: number;
    actions: number;
    changes: number;
    interventions: number;
    invitations: number;
}

interface Hour {
    hour: string;
    count: number;
}

const STATES: Record<string, string> = {
    running: 'läuft',
    closed: 'abgeschlossen',
    ended: 'abgeschlossen',
};

/** One number with its name and, where it leads somewhere, a link. */
function Tile({ label, value, href }: { label: string; value: number | string; href?: string }) {
    const body = (
        <>
            <span className="block text-3xl tabular-nums">{value}</span>
            <span className="text-sm text-[#e8e4d8]/70">{label}</span>
        </>
    );
    const frame = 'block rounded border border-[#c9a227]/30 bg-[#11141b] p-4';
    return href ? (
        <Link href={href} className={`${frame} hover:border-[#c9a227]`}>
            {body}
        </Link>
    ) : (
        <div className={frame}>{body}</div>
    );
}

/**
 * Player actions per hour: one series, thin bars on a shared baseline, a
 * title per bar for hover and a table for screen readers (dataviz rules).
 */
function Activity({ hours }: { hours: Hour[] }) {
    const highest = Math.max(1, ...hours.map((hour) => hour.count));
    return (
        <figure>
            <figcaption className="text-sm text-[#e8e4d8]/70">
                Spieleraktionen je Stunde (UTC), höchstens {highest}
            </figcaption>
            <div className="mt-2 flex h-32 items-end gap-0.5 border-b border-[#e8e4d8]/30" aria-hidden="true">
                {hours.map((hour) => (
                    <div
                        key={hour.hour}
                        title={`${hour.hour}: ${hour.count}`}
                        className="flex h-full flex-1 flex-col hover:bg-[#c9a227]/10"
                    >
                        <div style={{ flexGrow: highest - hour.count }} />
                        <div className="w-full rounded-t bg-[#c9a227]" style={{ flexGrow: hour.count }} />
                    </div>
                ))}
            </div>
            <div className="mt-1 flex justify-between text-xs text-[#e8e4d8]/60" aria-hidden="true">
                <span>{hours[0]?.hour}</span>
                <span>{hours[hours.length - 1]?.hour}</span>
            </div>
            <details className="mt-2 text-sm">
                <summary className="cursor-pointer">Als Tabelle</summary>
                <table className="mt-2 tabular-nums">
                    <caption className="sr-only">Spieleraktionen je Stunde</caption>
                    <thead>
                        <tr>
                            <th scope="col" className="pr-4 text-left">
                                Stunde
                            </th>
                            <th scope="col" className="text-right">
                                Aktionen
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        {hours.map((hour) => (
                            <tr key={hour.hour}>
                                <td className="pr-4">{hour.hour}</td>
                                <td className="text-right">{hour.count}</td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </details>
        </figure>
    );
}

/** The start page of the administration: what happened, at a glance (#170). */
export default function Uebersicht({
    round,
    clock,
    tiles,
    window_label: windowLabel,
    activity,
    latest_actions: latestActions,
    latest_interventions: latestInterventions,
}: {
    round: { number: number; state: string };
    clock: { running: boolean; time: string };
    tiles: Tiles;
    window_label: string;
    activity: Hour[];
    latest_actions: LogLine[];
    latest_interventions: LogLine[];
}) {
    return (
        <AdminLayout title="Übersicht">
            <p className="text-[#e8e4d8]/80">
                Runde {round.number} {STATES[round.state] ?? round.state}; Spieluhr{' '}
                {clock.running ? 'läuft' : 'angehalten'}, Spielzeit {clock.time}. Zeitfenster der Zahlen: {windowLabel}.
            </p>
            <section aria-label="Kennzahlen" className="mt-6 grid grid-cols-2 gap-3 md:grid-cols-3 xl:grid-cols-6">
                <Tile label="Spieler mit Reich" value={tiles.players} href="/admin/konten" />
                <Tile label="Aktiv im Zeitfenster" value={tiles.active} href="/admin/konten" />
                <Tile label="Spieleraktionen" value={tiles.actions} href="/admin/protokoll?rolle=spieler" />
                <Tile label="Änderungen der Admins" value={tiles.changes} href="/admin/protokoll?rolle=admin" />
                <Tile label="Eingriffe der Spielleitung" value={tiles.interventions} href="/admin/protokoll?rolle=gm" />
                <Tile label="Offene Einladungen" value={tiles.invitations} href="/admin/einladungen" />
            </section>
            <section aria-label="Aktivität" className="mt-8">
                <Activity hours={activity} />
            </section>
            <div className="mt-8 grid gap-8 2xl:grid-cols-2">
                <section aria-labelledby="eingriffe">
                    <h2 id="eingriffe" className="text-xl">
                        Letzte Eingriffe von Admins und Spielleitung
                    </h2>
                    <div className="mt-2">
                        <LogTable caption="Letzte Eingriffe" lines={latestInterventions} />
                    </div>
                </section>
                <section aria-labelledby="aktionen">
                    <h2 id="aktionen" className="text-xl">
                        Letzte Spieleraktionen
                    </h2>
                    <div className="mt-2">
                        <LogTable caption="Letzte Spieleraktionen" lines={latestActions} />
                    </div>
                </section>
            </div>
        </AdminLayout>
    );
}
