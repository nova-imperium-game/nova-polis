// The windows of the jump gates and of Ordal (okf/features/gates-ordal.md):
// „Sprungtore“ and „Ordal und Richtquarz“. The server sends the German texts
// as sections; this file only draws them. A gate picked here opens in the
// selection window of the map (`auswahl`, drawn in ./Karte.tsx).
import type { WindowDef } from './types';
import { Sections } from './Welt';

type SectionList = Parameters<typeof Sections>[0]['sections'];

export const gateWindows: WindowDef[] = [
    {
        key: 'tore',
        title: () => 'Sprungtore',
        render: (view) => <Sections sections={(view.sections as SectionList | undefined) ?? []} />,
    },
    {
        key: 'ord',
        title: () => 'Ordal und Richtquarz',
        render: (view) => <Sections sections={(view.sections as SectionList | undefined) ?? []} />,
    },
];
