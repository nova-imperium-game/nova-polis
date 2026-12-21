// The window „Chronik“ and its „Warum?“ (okf/features/v3-systemic-interplay.md,
// sections 1 and 5): the facts of the realm in one frame and the chain of
// causes of one fact. The server sends the German texts; this file draws them
// with the stable handles of the e2e tests (`data-fact`, `data-cause`, …).
import type { WindowDef, WindowView } from './types';

interface Fact {
    id: number;
    kind: string;
    actor: string;
    weight: number;
    place: string;
    time: number;
    cause: string;
    major: boolean;
    note: string;
    why: string;
}

function FactRow({ fact, withWhy }: { fact: Fact; withWhy: boolean }) {
    return (
        <li
            className="flex items-baseline justify-between gap-2 border-t border-[#c9a227]/20 py-1"
            data-fact={fact.id}
            data-kind={fact.kind}
            data-actor={fact.actor}
            data-weight={fact.weight}
            data-place={fact.place}
            data-time={fact.time}
            data-cause={fact.cause}
            data-major={fact.major ? 'true' : undefined}
        >
            <span>{fact.note}</span>
            {withWhy && (
                <button type="button" className="btn-small" data-n="dtopen" data-a={fact.why}>
                    Warum?
                </button>
            )}
        </li>
    );
}

function List({ view }: { view: WindowView }) {
    const facts = (view.facts as Fact[] | undefined) ?? [];
    return (
        <div>
            <p>Tempo der Regie: {typeof view.pace === 'string' ? view.pace : ''}</p>
            {facts.length === 0 ? (
                <p className="mt-2">Noch ist nichts geschehen.</p>
            ) : (
                <ul className="mt-2">
                    {facts.map((fact) => (
                        <FactRow key={fact.id} fact={fact} withWhy />
                    ))}
                </ul>
            )}
        </div>
    );
}

function Reasons({ view }: { view: WindowView }) {
    const steps = (view.steps as Fact[] | undefined) ?? [];
    const origin = view.origin as { handle: string; text: string } | undefined;
    return (
        <div>
            <ul>
                {steps.map((fact) => (
                    <FactRow key={fact.id} fact={fact} withWhy={false} />
                ))}
            </ul>
            {origin && (
                <p className="mt-2 border-t border-[#c9a227]/40 pt-2" data-origin={origin.handle}>
                    {origin.text}
                </p>
            )}
        </div>
    );
}

export const chronicleWindows: WindowDef[] = [
    {
        key: 'chronik',
        title: () => 'Chronik',
        render: (view: WindowView) => <List view={view} />,
    },
    {
        key: 'warum:',
        prefix: true,
        title: () => 'Warum?',
        render: (view: WindowView) => <Reasons view={view} />,
    },
];
