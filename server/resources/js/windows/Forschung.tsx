// The windows of research (okf/features/research-astronomy.md): the tree
// with its goal, Astronomie with the Dyson swarm, the Kommandozentrale and the
// tour through the stages. The server sends the German texts in sections;
// this file only draws them with the sections of the worlds.
import type { WindowDef, WindowView } from './types';
import { Sections } from './Welt';

type SectionList = Parameters<typeof Sections>[0]['sections'];

function titled(fallback: string) {
    return (_key: string, view: WindowView | null) => (typeof view?.title === 'string' ? view.title : fallback);
}

function render(view: WindowView) {
    return <Sections sections={(view.sections as SectionList | undefined) ?? []} />;
}

export const researchWindows: WindowDef[] = [
    { key: 'research', title: titled('Forschung'), render },
    { key: 'astro', title: titled('Astronomie'), render },
    { key: 'cmd', title: titled('Kommandozentrale'), render },
    { key: 'rundgang', title: titled('Rundgang durch eine Runde'), render },
];
