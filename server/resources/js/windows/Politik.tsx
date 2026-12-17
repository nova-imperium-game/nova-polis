// The windows of politics (okf/features/politics.md): „Hof und Politik“
// with its tabs, the detail windows of laws (`gz:`), the council and its
// proposals, demands and uprisings, „Das Reich“ with reports and sectors,
// and the empire overview (`tabellen`). The server sends the German texts;
// this file only draws them. Buttons carry `data-n`/`data-a`.
import type { Shell } from '../shell/ShellContext';
import type { WindowDef, WindowView } from './types';
import { Sections } from './Welt';

interface Tab {
    key: string;
    label: string;
    active: boolean;
}

type SectionList = Parameters<typeof Sections>[0]['sections'];

function Page({ view }: { view: WindowView }) {
    const tabs = (view.tabs as Tab[] | undefined) ?? [];
    const sections = (view.sections as SectionList | undefined) ?? [];
    return (
        <div>
            {tabs.length > 0 && (
                <nav className="flex flex-wrap gap-2" aria-label="Reiter">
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
            <Sections sections={sections} />
        </div>
    );
}

interface Column {
    key: string;
    label: string;
    sum?: 'sum' | 'mean';
}

interface Row {
    name: string;
    open: string;
    cells: Record<string, string | number>;
    critical: boolean;
}

interface Table {
    columns: Column[];
    rows: Row[];
    page: number;
    pages: number;
    total: number;
    sums: Record<string, number>;
    sort: { key: string; up: boolean } | null;
}

/** The argument of the window: the page and, when sorted, the column. */
function argument(page: number, order: Table['sort']): string {
    return order ? `seite:${page}:${order.key}:${order.up ? 'auf' : 'ab'}` : `seite:${page}`;
}

function total(data: Table, column: Column): string {
    const value = data.sums[column.key];
    if (!column.sum || value === undefined) return '';
    return column.sum === 'mean' ? `Ø ${value}` : value.toLocaleString('de-DE');
}

// One page of the worlds comes from the server, sorted there, with the sums
// over every world (hundreds of worlds do not travel at once).
function Overview({ view, shell }: { view: WindowView; shell: Shell }) {
    const data = view.table as Table | undefined;
    if (!data) return null;
    const order = data.sort;
    const show = (page: number, sort: Table['sort']) => shell.open('tabellen', argument(page, sort));
    const next = (key: string): Table['sort'] =>
        order?.key !== key ? { key, up: true } : order.up ? { key, up: false } : null;
    return (
        <div className="overflow-x-auto">
            <table className="w-full text-sm">
                <thead>
                    <tr>
                        <th className="text-left">Welt</th>
                        {data.columns.map((column) => {
                            const active = order?.key === column.key;
                            return (
                                <th
                                    key={column.key}
                                    className="text-right"
                                    aria-sort={active ? (order.up ? 'ascending' : 'descending') : 'none'}
                                >
                                    <button
                                        type="button"
                                        className="btn-text uppercase"
                                        onClick={() => show(1, next(column.key))}
                                    >
                                        {column.label}
                                        {active ? (order.up ? ' ▲' : ' ▼') : ''}
                                    </button>
                                </th>
                            );
                        })}
                    </tr>
                </thead>
                <tbody>
                    {data.rows.map((entry) => (
                        <tr key={entry.name} className={entry.critical ? 'font-bold text-[#f0a080]' : ''}>
                            <td>
                                <button type="button" className="btn-small" data-n="p6wgo" data-a={entry.open}>
                                    {entry.name}
                                </button>
                            </td>
                            {data.columns.map((column) => {
                                const cell = entry.cells[column.key];
                                return (
                                    <td key={column.key} className="text-right">
                                        {typeof cell === 'number' ? cell.toLocaleString('de-DE') : cell}
                                    </td>
                                );
                            })}
                        </tr>
                    ))}
                </tbody>
                <tfoot>
                    <tr>
                        <td>{data.total} Welten</td>
                        {data.columns.map((column) => (
                            <td key={column.key} className="text-right">
                                {total(data, column)}
                            </td>
                        ))}
                    </tr>
                </tfoot>
            </table>
            <nav className="mt-2 flex items-center gap-2" aria-label="Seiten">
                <button
                    type="button"
                    className="btn-small"
                    disabled={data.page <= 1}
                    onClick={() => show(data.page - 1, order)}
                >
                    Vorige Seite
                </button>
                <span>
                    Seite {data.page} von {data.pages}
                </span>
                <button
                    type="button"
                    className="btn-small"
                    disabled={data.page >= data.pages}
                    onClick={() => show(data.page + 1, order)}
                >
                    Nächste Seite
                </button>
            </nav>
        </div>
    );
}

const titled = (fallback: string) => (_key: string, view: WindowView | null) =>
    typeof view?.title === 'string' ? view.title : fallback;

const page = (key: string, fallback: string, prefix = false): WindowDef => ({
    key,
    prefix,
    title: titled(fallback),
    render: (view) => <Page view={view} />,
});

export const politicsWindows: WindowDef[] = [
    page('politik', 'Hof und Politik'),
    page('politik:gesetze', 'Gesetze'),
    page('politik:welten', 'Welten'),
    page('gz:', 'Gesetz', true),
    page('rat', 'Der Rat'),
    page('rat:', 'Vorschlag', true),
    page('reich', 'Das Reich'),
    page('reich:meldungen', 'Meldungen'),
    page('reich:sektoren', 'Sektoren'),
    page('forderung:', 'Forderung', true),
    page('aufstand:', 'Aufstand', true),
    {
        key: 'tabellen',
        title: titled('Reichsübersicht'),
        render: (view, shell) => <Overview view={view} shell={shell} />,
    },
];
