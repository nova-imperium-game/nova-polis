// The windows of politics (okf/features/politics.md): „Hof und Politik“
// with its tabs, the detail windows of laws (`gz:`), the council and its
// proposals, demands and uprisings, „Das Reich“ with reports and sectors,
// and the empire overview (`tabellen`). The server sends the German texts;
// this file only draws them. Buttons carry `data-n`/`data-a`.
import { useState } from 'react';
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

type Order = { key: string; up: boolean } | null;

function sorted(rows: Row[], order: Order): Row[] {
    if (!order) return rows;
    const factor = order.up ? 1 : -1;
    return [...rows].sort((left, right) => {
        const first = left.cells[order.key] ?? '';
        const second = right.cells[order.key] ?? '';
        if (typeof first === 'number' && typeof second === 'number') return (first - second) * factor;
        return String(first).localeCompare(String(second), 'de') * factor;
    });
}

function total(rows: Row[], column: Column): string {
    const values = rows
        .map((entry) => entry.cells[column.key])
        .filter((cell): cell is number => typeof cell === 'number');
    if (!column.sum || values.length === 0) return '';
    const total = values.reduce((left, right) => left + right, 0);
    return column.sum === 'mean' ? `Ø ${Math.round(total / values.length)}` : total.toLocaleString('de-DE');
}

function Overview({ view }: { view: WindowView }) {
    const data = view.table as { columns: Column[]; rows: Row[] } | undefined;
    const [order, setOrder] = useState<Order>(null);
    if (!data) return null;
    const next = (key: string): Order =>
        order?.key !== key ? { key, up: true } : order.up ? { key, up: false } : null;
    const rows = sorted(data.rows, order);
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
                                        onClick={() => setOrder(next(column.key))}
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
                    {rows.map((entry) => (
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
                        <td>{rows.length} Welten</td>
                        {data.columns.map((column) => (
                            <td key={column.key} className="text-right">
                                {total(rows, column)}
                            </td>
                        ))}
                    </tr>
                </tfoot>
            </table>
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
        render: (view) => <Overview view={view} />,
    },
];
