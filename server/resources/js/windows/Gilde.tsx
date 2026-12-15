// The windows of missions and guilds (okf/features/missions-guilds.md): the
// list „Missionen“, a mission, the inventory, the guild with its tabs, a call
// for help and the fee. The server sends the German texts in sections; this
// file only draws them. Buttons carry `data-n`/`data-a`, so the shell runs
// them; a tab opens its window with `open`.
import type { WindowDef, WindowView } from './types';
import { Sections } from './Welt';

interface Tab {
    key: string;
    label: string;
    active: boolean;
}

type SectionList = Parameters<typeof Sections>[0]['sections'];

function Panel({ view }: { view: WindowView }) {
    const tabs = (view.tabs as Tab[] | undefined) ?? [];
    const sections = (view.sections as SectionList | undefined) ?? [];
    return (
        <div>
            {tabs.length > 0 && (
                <nav className="flex gap-2" aria-label="Reiter">
                    {tabs.map((choice) => (
                        <button
                            key={choice.key}
                            type="button"
                            className="btn-small"
                            aria-pressed={choice.active}
                            data-n="open"
                            data-a={choice.key}
                        >
                            {choice.label}
                        </button>
                    ))}
                </nav>
            )}
            {typeof view.intro === 'string' && <p className="mt-2 text-sm opacity-80">{view.intro}</p>}
            <Sections sections={sections} />
        </div>
    );
}

const titled = (fallback: string) => (key: string, view: WindowView | null) =>
    typeof view?.title === 'string' ? view.title : fallback || key;

const panel = (key: string, fallback: string, prefix = false): WindowDef => ({
    key,
    prefix,
    title: titled(fallback),
    render: (view) => <Panel view={view} />,
});

export const missionWindows: WindowDef[] = [
    panel('missionen', 'Missionen'),
    panel('missionen:', 'Missionen', true),
    panel('mis:', '', true),
    panel('inventar', 'Inventar und Ausrüstung'),
];

export const guildWindows: WindowDef[] = [
    panel('gilde', 'Gilde'),
    panel('gilde:', 'Gilde', true),
    panel('ruf:', 'Ruf der Gilde', true),
    panel('gabgabe', 'Gildenabgabe'),
];
