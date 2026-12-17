// The windows of the map (okf/architecture/map.md): the detail window of what
// was picked on the map, the `#sel` of the study. Its view comes from the
// server (server/src/game/map.rs); the systems fill it per kind later.
import { showOnMap } from '../map/Karte';
import type { WindowDef } from './types';
import { Sections } from './Welt';

type SectionList = Parameters<typeof Sections>[0]['sections'];

/** A part a system adds to the window (server/src/game/map.rs). */
interface Part {
    title?: string;
    lines?: string[];
    actions?: { n: string; a: string; label: string; enabled?: boolean }[];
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
                        {(part.actions ?? []).map((action) => (
                            <button
                                key={`${action.n}:${action.a}`}
                                type="button"
                                className="btn-small mt-1 mr-2"
                                data-n={action.n}
                                data-a={action.a}
                                disabled={action.enabled === false}
                            >
                                {action.label}
                            </button>
                        ))}
                    </section>
                ))}
                <button type="button" className="btn-small mt-2" onClick={() => showOnMap(String(view.target))}>
                    Auf der Karte zeigen
                </button>
                {Array.isArray(view.sections) && <Sections sections={view.sections as SectionList} />}
            </div>
        ),
    },
];
