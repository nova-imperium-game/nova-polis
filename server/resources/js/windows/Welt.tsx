// The windows of the worlds (okf/features/universe-worlds.md): a world with
// its tabs „Bauen“ and „Überblick“, the window of a good that is short, and
// the list of all worlds. The server sends the German texts; this file only
// draws them. Buttons carry `data-n`/`data-a`, so the shell runs them.
import { useState } from 'react';
import type { WindowDef, WindowView } from './types';

interface Button {
    label: string;
    name: string;
    argument: string;
    enabled: boolean;
    /** A number set before pressing, sent as `:<n>` after the argument. */
    amount?: number;
}

interface Line {
    text: string;
    note?: string;
    warn: boolean;
    buttons?: Button[];
}

interface Section {
    heading: string;
    lines: Line[];
}

interface Tab {
    key: string;
    label: string;
    active: boolean;
}

interface WorldRow {
    handle: string;
    name: string;
    place: string;
    capital: boolean;
    alert: { title: string; tab: string } | null;
}

function AmountButton({ button }: { button: Button }) {
    const [amount, setAmount] = useState(button.amount ?? 1);
    return (
        <span className="btn-amount inline-flex items-center gap-1">
            <input
                type="number"
                min={1}
                value={amount}
                aria-label={`Anzahl für ${button.label}`}
                className="input-small w-24"
                onChange={(event) => setAmount(Math.max(1, Math.floor(Number(event.target.value)) || 1))}
            />
            <button
                type="button"
                className="btn-small disabled:opacity-50"
                data-n={button.name}
                data-a={`${button.argument}:${amount}`}
                disabled={!button.enabled}
            >
                {button.label}
            </button>
        </span>
    );
}

function ActionButton({ button }: { button: Button }) {
    if (button.amount !== undefined) return <AmountButton button={button} />;
    return (
        <button
            type="button"
            className="btn-small disabled:opacity-50"
            data-n={button.name}
            data-a={button.argument}
            data-next-step={button.name === 'nextstep' ? '' : undefined}
            disabled={!button.enabled}
        >
            {button.label}
        </button>
    );
}

/** The buttons of a line form one segmented control (D5 names it as the way to offer more than three choices). */
function ButtonRow({ buttons }: { buttons: Button[] }) {
    const items = buttons.map((button) => <ActionButton key={`${button.name}${button.argument}`} button={button} />);
    const [, second] = items;
    if (!second) return <>{items}</>;
    return <span className="seg btn-stack">{items}</span>;
}

export function Sections({ sections }: { sections: Section[] }) {
    return (
        <>
            {sections.map((section) => (
                <section key={section.heading} className="mt-3">
                    <h3 className="text-xs tracking-wide opacity-80">{section.heading}</h3>
                    <ul>
                        {section.lines.map((line) => (
                            <li
                                key={`${line.text}${line.note ?? ''}`}
                                className={`btn-stack mt-1 ${line.warn ? 'text-[#f0a080]' : ''}`}
                            >
                                <span>
                                    {line.text}
                                    {line.note && <small className="block opacity-80">{line.note}</small>}
                                </span>
                                <ButtonRow buttons={line.buttons ?? []} />
                            </li>
                        ))}
                    </ul>
                </section>
            ))}
        </>
    );
}

function World({ view }: { view: WindowView }) {
    const tabs = (view.tabs as Tab[] | undefined) ?? [];
    const sections = (view.sections as Section[] | undefined) ?? [];
    return (
        <div>
            <nav className="flex gap-2" aria-label="Reiter">
                {tabs.map((choice) => (
                    <button
                        key={choice.key}
                        type="button"
                        className="btn-small"
                        aria-pressed={choice.active}
                        data-n="p6wgo"
                        data-a={choice.key}
                    >
                        {choice.label}
                    </button>
                ))}
            </nav>
            <Sections sections={sections} />
        </div>
    );
}

export function WorldRows({ rows }: { rows: WorldRow[] }) {
    return (
        <ul>
            {rows.map((entry) => (
                <li key={entry.place} className="btn-stack mt-2">
                    <span>
                        <b>{entry.name}</b>
                        {entry.capital && <small> Hauptwelt</small>}
                    </span>
                    <button
                        type="button"
                        className="btn-small"
                        data-n="p6wgo"
                        data-a={`${entry.handle}:bauen`}
                        aria-label={`${entry.name}: Bauen`}
                    >
                        Bauen
                    </button>
                    <button
                        type="button"
                        className="btn-small"
                        data-n="p6wgo"
                        data-a={`${entry.handle}:werft`}
                        aria-label={`${entry.name}: Schiffsbau`}
                    >
                        Schiffsbau
                    </button>
                    {entry.alert && (
                        <button
                            type="button"
                            className="btn-small text-[#ffb4a4]"
                            data-n="p6wgo"
                            data-a={`${entry.handle}:${entry.alert.tab}`}
                            aria-label={`${entry.name}: ${entry.alert.title}`}
                        >
                            {entry.alert.title}
                        </button>
                    )}
                </li>
            ))}
        </ul>
    );
}

export const worldWindows: WindowDef[] = [
    {
        key: 'world:',
        prefix: true,
        title: (key, view) => (typeof view?.title === 'string' ? view.title : key),
        render: (view) => <World view={view} />,
    },
    {
        key: 'welten',
        title: () => 'Weltenliste',
        render: (view) => <WorldRows rows={(view.worlds as WorldRow[] | undefined) ?? []} />,
    },
];
