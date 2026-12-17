// The windows of the map (okf/architecture/map.md): the detail window of what
// was picked on the map, the `#sel` of the study. Its view comes from the
// server (server/src/game/map.rs); the systems fill it per kind later.
import { showOnMap } from '../map/Karte';
import type { CardAction } from '../map/Schnellmenue';
import type { WindowDef } from './types';
import { Sections } from './Welt';

type SectionList = Parameters<typeof Sections>[0]['sections'];

/** A part a system adds to the window (server/src/game/map.rs). */
interface Part {
    title?: string;
    lines?: string[];
}

/** The card „Was kann ich hier tun?“ (study §27): the usual action first and
 * marked, each row with its cost or effect, a locked one grey with its reason. */
function Card({ actions }: { actions: CardAction[] }) {
    return (
        <section className="mt-2">
            <h3 className="font-semibold">Was kann ich hier tun?</h3>
            {actions.length === 0 ? (
                <p data-keine-aktion="">Hier gibt es nichts zu tun.</p>
            ) : (
                <div data-aktionen="" className="flex flex-col items-start gap-1">
                    {actions.map((action) => (
                        <div key={`${action.n}:${action.a}`}>
                            <button
                                type="button"
                                className="btn-small"
                                data-n={action.n}
                                data-a={action.a}
                                data-haupt={action.main ? 'true' : undefined}
                                disabled={action.lock !== undefined}
                                aria-disabled={action.lock !== undefined ? 'true' : undefined}
                            >
                                {action.label}
                                {action.detail && <span className="block text-sm">{action.detail}</span>}
                            </button>
                            {action.lock !== undefined && (
                                <p data-grund="" className="text-sm">
                                    {action.lock}
                                </p>
                            )}
                        </div>
                    ))}
                </div>
            )}
        </section>
    );
}

export const mapWindows: WindowDef[] = [
    {
        key: 'auswahl',
        title: (_key, view) => (typeof view?.name === 'string' ? view.name : 'Auswahl'),
        render: (view) => (
            <div>
                <p>
                    {String(view.kind)} {String(view.path)}
                    {view.owned === true ? ' · deine Welt' : ''}
                </p>
                {view.fog === true && <p>Im Nebel: du weißt nicht, was hier liegt.</p>}
                {((view.parts as Part[] | undefined) ?? []).map((part, index) => (
                    <section key={part.title ?? index} className="mt-2">
                        {part.title && <h3 className="font-semibold">{part.title}</h3>}
                        {(part.lines ?? []).map((line) => (
                            <p key={line}>{line}</p>
                        ))}
                    </section>
                ))}
                <Card actions={(view.actions as CardAction[] | undefined) ?? []} />
                <button type="button" className="btn-small mt-2" onClick={() => showOnMap(String(view.target))}>
                    Auf der Karte zeigen
                </button>
                {Array.isArray(view.sections) && <Sections sections={view.sections as SectionList} />}
            </div>
        ),
    },
];
