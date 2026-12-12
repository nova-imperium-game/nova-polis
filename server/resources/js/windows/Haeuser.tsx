// The windows of the houses, the succession and influence
// (okf/features/houses-succession.md, okf/features/influence.md). The server
// sends the German texts in sections; this file only draws them. Buttons carry
// `data-n`/`data-a`, so the shell runs them.
import type { WindowDef, WindowView } from './types';
import { Sections } from './Welt';

type SectionList = Parameters<typeof Sections>[0]['sections'];

function Sectioned({ view }: { view: WindowView }) {
    const intro = typeof view.intro === 'string' ? view.intro : null;
    return (
        <div>
            {intro && <p className="text-sm opacity-80">{intro}</p>}
            <Sections sections={(view.sections as SectionList | undefined) ?? []} />
        </div>
    );
}

function titled(fallback: string): WindowDef['title'] {
    return (_key, view) => (typeof view?.title === 'string' ? view.title : fallback);
}

const render: WindowDef['render'] = (view) => <Sectioned view={view} />;

export const houseWindows: WindowDef[] = [
    { key: 'politik:thron', title: titled('Thronfolge'), render },
    { key: 'politik:haeuser', title: titled('Häuser'), render },
    { key: 'politik:haus:', prefix: true, title: titled('Haus'), render },
    { key: 'erbstreit', title: titled('Erbstreit'), render },
    { key: 'einfluss', title: titled('Einfluss und Korridore'), render },
    { key: 'einfluss:', prefix: true, title: titled('Einfluss'), render },
];
