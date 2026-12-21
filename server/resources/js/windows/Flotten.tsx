// The windows of the fleets (okf/features/fleets-battle.md): the
// construction kit and its designs, the fleets with stance, commander and the
// free captains, the known targets, the attack on a world, the defence of an
// own world, the joint attack, the mother ships and the letters of marque.
// The server sends the German texts as sections; this file only draws them.
// The shipyard of a world is a tab of the world window (./Welt.tsx).
import type { WindowDef, WindowView } from './types';
import { Sections } from './Welt';

type SectionList = Parameters<typeof Sections>[0]['sections'];

function titled(fallback: string) {
    return (_key: string, view: WindowView | null) => (typeof view?.title === 'string' ? view.title : fallback);
}

function drawn(view: WindowView) {
    return <Sections sections={(view.sections as SectionList | undefined) ?? []} />;
}

export const fleetWindows: WindowDef[] = [
    { key: 'werft', title: titled('Flottenbaukasten'), render: drawn },
    { key: 'werft:', prefix: true, title: titled('Entwurf'), render: drawn },
    { key: 'flotten', title: titled('Flotten und Kommandeure'), render: drawn },
    { key: 'ziele', title: titled('Ziele'), render: drawn },
    { key: 'angriff:', prefix: true, title: titled('Angriff'), render: drawn },
    { key: 'abwehr:', prefix: true, title: titled('Abwehr'), render: drawn },
    { key: 'verband', title: titled('Verbandsangriff'), render: drawn },
    { key: 'mutter', title: titled('Mutterschiffe'), render: drawn },
    { key: 'kaperbriefe', title: titled('Kaperbriefe'), render: drawn },
];
