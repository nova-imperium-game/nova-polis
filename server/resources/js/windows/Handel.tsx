// The windows of trade (okf/features/trade-convoys-pirates.md): the Börse,
// routes and markets, one route, a consumer without supply and what runs by
// itself. The server sends the German texts; this file only draws them.
import type { WindowDef, WindowView } from './types';
import { Sections } from './Welt';

type Section = Parameters<typeof Sections>[0]['sections'][number];

function TradeWindow({ view }: { view: WindowView }) {
    return <Sections sections={(view.sections as Section[] | undefined) ?? []} />;
}

const titled = (fallback: string) => (key: string, view: WindowView | null) =>
    typeof view?.title === 'string' ? view.title : fallback || key;

export const tradeWindows: WindowDef[] = [
    { key: 'boerse', title: titled('Börse'), render: (view) => <TradeWindow view={view} /> },
    { key: 'handel', title: titled('Handel und Routen'), render: (view) => <TradeWindow view={view} /> },
    { key: 'verwalt', title: titled('Reichsverwaltung'), render: (view) => <TradeWindow view={view} /> },
    { key: 'route:', prefix: true, title: titled(''), render: (view) => <TradeWindow view={view} /> },
    { key: 'nachschub:', prefix: true, title: titled(''), render: (view) => <TradeWindow view={view} /> },
];
