// The window of a battle (okf/features/fleets-battle.md, „Battle window and
// orders“): the tabs „Lage“ and „Befehl“ and the order sheet. The server
// sends the German texts and the choices; the sheet keeps what the player
// picks until „Befehl geben“ sends it as one action.
import { useState } from 'react';
import type { WindowDef, WindowView } from './types';
import { Sections } from './Welt';

type SectionList = Parameters<typeof Sections>[0]['sections'];

interface Tab {
    key: string;
    label: string;
    active: boolean;
}

interface Choice {
    code: string;
    label: string;
    note: string;
    enabled: boolean;
}

interface Row {
    key: string;
    heading: string;
    chosen: string;
    options: Choice[];
}

interface SheetView {
    rows: Row[];
    button: { label: string; name: string; argument: string; enabled: boolean };
}

/** The rows the battle reads, in the order of the action's argument. */
const SENT = ['haltung', 'position', 'ziel', 'energie'];

function OrderSheet({ sheet }: { sheet: SheetView }) {
    const [chosen, setChosen] = useState<Record<string, string>>(() =>
        Object.fromEntries(sheet.rows.map((entry) => [entry.key, entry.chosen])),
    );
    const argument = [sheet.button.argument, ...SENT.map((sent) => chosen[sent] ?? '')].join(':');
    return (
        <div className="mt-3">
            {sheet.rows.map((entry) => (
                <fieldset key={entry.key} className="mt-2">
                    <legend className="text-xs tracking-wide opacity-80">{entry.heading}</legend>
                    <div className="flex flex-wrap gap-2">
                        {entry.options.map((choice) => (
                            <button
                                key={choice.code}
                                type="button"
                                className="btn-small uppercase disabled:opacity-50"
                                aria-pressed={chosen[entry.key] === choice.code}
                                title={choice.note}
                                disabled={!choice.enabled}
                                onClick={() => setChosen((before) => ({ ...before, [entry.key]: choice.code }))}
                            >
                                {choice.label}
                            </button>
                        ))}
                    </div>
                    <small className="block opacity-80">
                        {entry.options.find((choice) => choice.code === chosen[entry.key])?.note}
                    </small>
                </fieldset>
            ))}
            <button
                type="button"
                className="btn-small mt-3 disabled:opacity-50"
                data-n={sheet.button.name}
                data-a={argument}
                disabled={!sheet.button.enabled}
            >
                {sheet.button.label}
            </button>
        </div>
    );
}

function Battle({ view }: { view: WindowView }) {
    const tabs = (view.tabs as Tab[] | undefined) ?? [];
    const sheet = view.sheet as SheetView | undefined;
    return (
        <div>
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
            <Sections sections={(view.sections as SectionList | undefined) ?? []} />
            {sheet && <OrderSheet sheet={sheet} />}
        </div>
    );
}

export const battleWindows: WindowDef[] = [
    {
        key: 'schlacht:',
        prefix: true,
        title: (_key, view) => (typeof view?.title === 'string' ? view.title : 'Schlacht'),
        render: (view) => <Battle view={view} />,
    },
    {
        // The report of a finished battle: „Ergebnis“ and the step-by-step „Verlauf“.
        key: 'schlachtbericht:',
        prefix: true,
        title: (_key, view) => (typeof view?.title === 'string' ? view.title : 'Schlachtbericht'),
        render: (view) => <Battle view={view} />,
    },
];
