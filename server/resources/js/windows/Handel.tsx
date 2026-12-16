// The windows of trade (okf/features/trade-convoys-pirates.md): the Börse,
// routes and markets, one route, a consumer without supply and what runs by
// itself. The server sends the German texts; this file only draws them.
import type { MapFilter } from '../map/filters';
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
    { key: 'hanse', title: titled('Geld der Hanse'), render: (view) => <TradeWindow view={view} /> },
    { key: 'verwalt', title: titled('Reichsverwaltung'), render: (view) => <TradeWindow view={view} /> },
    { key: 'handelshaus', title: titled('Handelshaus'), render: (view) => <TradeWindow view={view} /> },
    { key: 'route:', prefix: true, title: titled(''), render: (view) => <TradeWindow view={view} /> },
    { key: 'nachschub:', prefix: true, title: titled(''), render: (view) => <TradeWindow view={view} /> },
];

/** The filters of trade on the map (server: polis_core::trade::marks). */
export const tradeFilters: MapFilter[] = [
    {
        key: 'konvoi',
        label: 'Handelsrouten und Konvois',
        hint: 'Wo deine Konvois gerade fliegen, hin und zurück.',
        kinds: ['konvoi'],
        shownAtFirst: true,
        presets: ['handel'],
    },
    {
        key: 'strom',
        label: 'Rohstoffströme',
        hint: 'Welcher Rohstoff auf welcher deiner Routen fließt.',
        kinds: ['strom'],
        shownAtFirst: false,
        presets: ['handel'],
    },
    {
        key: 'piraten',
        label: 'Piratengebiete',
        hint: 'Wo Plünderer lauern und welche Route sie bedrohen.',
        kinds: ['piraten'],
        shownAtFirst: true,
        presets: ['handel', 'krieg', 'reich'],
    },
];
