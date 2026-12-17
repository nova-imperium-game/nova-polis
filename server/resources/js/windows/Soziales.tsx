// The window „Soziales“ (okf/features/friends.md): friends, offers and the
// realms to name. The server sends the German texts in sections; this file
// only draws them with the sections of the worlds.
import type { WindowDef, WindowView } from './types';
import { Sections } from './Welt';

type SectionList = Parameters<typeof Sections>[0]['sections'];

export const socialWindows: WindowDef[] = [
    {
        key: 'soziales',
        title: () => 'Soziales',
        render: (view: WindowView) => <Sections sections={(view.sections as SectionList | undefined) ?? []} />,
    },
];
