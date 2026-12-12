// The windows of the ground war (okf/features/ground-war.md): „Bodenkrieg“
// with the construction kit, the armies and their landings; the hex field
// of a world; and the window before and after a battle. The server sends
// the German texts and what is possible; this file only draws them. Buttons
// with `data-n`/`data-a` run through the shell; picking an army on the field
// is local to the window.
import { useState } from 'react';
import type { WindowDef, WindowView } from './types';

interface Choice {
    code: string;
    label: string;
}

interface Builder {
    classes: Choice[];
    weapons: Choice[];
    armours: Choice[];
    gears: Choice[];
    prices: Record<string, string>;
    nameMax: number;
}

interface RaiseButton {
    label: string;
    argument: string;
    enabled: boolean;
}

interface DesignRow {
    id: number;
    name: string;
    parts: string;
    price: string;
    raise: RaiseButton[];
}

interface Regiment {
    name: string;
    class: string;
    men: number;
    full: number;
}

interface Landing {
    label: string;
    argument: string;
    note: string;
    enabled: boolean;
}

interface ArmyView {
    id: number;
    name: string;
    mine: boolean;
    hex: number | null;
    men: string;
    strength: number;
    regiments: Regiment[];
    tactic: string;
    steps?: number;
    stance?: string;
    acted?: boolean;
    tacticCode?: string;
    reach?: { hex: number; steps: number }[];
    targets?: { id: number; window: string }[];
    status?: string;
    field?: string;
    landing?: Landing[];
    fuel?: string;
}

interface Hex {
    hex: number;
    terrain: string;
    label: string;
    effect: string;
}

interface Stance {
    code: string;
    label: string;
    steps: number;
}

interface Tactic {
    code: string;
    label: string;
    effect: string;
}

const PICKS = ['classes', 'weapons', 'armours', 'gears'] as const;
type Pick = (typeof PICKS)[number];

const PICK_TITLES: Record<Pick, string> = {
    classes: 'Klasse',
    weapons: 'Bewaffnung',
    armours: 'Panzerung',
    gears: 'Ausrüstung',
};

/** The fill of a terrain on the hex field. */
const TERRAIN_FILL: Record<string, string> = {
    ebene: '#2c2218',
    ruinen: '#39322b',
    hoehe: '#3d3a1c',
    krater: '#0b0907',
    vorstadt: '#3a2a1c',
    festung: '#4a2418',
    landezone: '#16301e',
};

const HEX_SHAPE = 'polygon(50% 0%, 100% 25%, 100% 75%, 50% 100%, 0% 75%, 0% 25%)';

function Regiments({ regiments }: { regiments: Regiment[] }) {
    return (
        <ul className="text-sm">
            {regiments.map((regiment, index) => (
                <li key={`${regiment.name}${index}`}>
                    {regiment.name} ({regiment.class}): {regiment.men} von {regiment.full} Mann
                </li>
            ))}
        </ul>
    );
}

function Designer({ builder }: { builder: Builder }) {
    const [picked, setPicked] = useState<Record<Pick, string>>({
        classes: builder.classes[0]?.code ?? '',
        weapons: builder.weapons[0]?.code ?? '',
        armours: builder.armours[1]?.code ?? builder.armours[0]?.code ?? '',
        gears: builder.gears[0]?.code ?? '',
    });
    const [name, setName] = useState('');
    const codes = PICKS.map((pick) => picked[pick]).join(':');
    return (
        <section className="mt-3">
            <h3 className="text-xs tracking-wide opacity-80">TRUPPEN-BAUKASTEN</h3>
            <label className="mt-1 block text-sm">
                Name des Entwurfs{' '}
                <input
                    className="border border-[#5a4630] bg-transparent px-1"
                    value={name}
                    maxLength={builder.nameMax}
                    onChange={(event) => setName(event.target.value)}
                />
            </label>
            {PICKS.map((pick) => (
                <div
                    key={pick}
                    className="mt-1 flex flex-wrap items-center gap-1"
                    role="group"
                    aria-label={PICK_TITLES[pick]}
                >
                    <span className="text-sm">{PICK_TITLES[pick]}:</span>
                    {builder[pick].map((choice) => (
                        <button
                            key={choice.code}
                            type="button"
                            className="btn-small"
                            aria-pressed={picked[pick] === choice.code}
                            onClick={() => setPicked({ ...picked, [pick]: choice.code })}
                        >
                            {choice.label}
                        </button>
                    ))}
                </div>
            ))}
            <p className="mt-1 text-sm">{builder.prices[codes]}</p>
            <button
                type="button"
                className="btn-small mt-1 disabled:opacity-50"
                data-n="lkentwurf"
                data-a={`${codes}/${name.trim()}`}
                disabled={name.trim() === ''}
            >
                Entwurf speichern
            </button>
        </section>
    );
}

function Overview({ view }: { view: WindowView }) {
    const designs = (view.designs as DesignRow[] | undefined) ?? [];
    const armies = (view.armies as ArmyView[] | undefined) ?? [];
    const fronts = (view.fronts as { text: string; window: string }[] | undefined) ?? [];
    const reports = (view.reports as string[] | undefined) ?? [];
    return (
        <div>
            <section>
                <h3 className="text-xs tracking-wide opacity-80">FELDZÜGE</h3>
                {fronts.length === 0 && <p className="text-sm">Kein Feldzug.</p>}
                {fronts.map((front) => (
                    <div key={front.window} className="mt-1 flex flex-wrap items-center gap-2">
                        <span>{front.text}</span>
                        <button type="button" className="btn-small" data-n="open" data-a={front.window}>
                            Zum Feld
                        </button>
                    </div>
                ))}
            </section>
            <section className="mt-3">
                <h3 className="text-xs tracking-wide opacity-80">ARMEEN</h3>
                {armies.length === 0 && (
                    <p className="text-sm">Noch keine Armee. Hebe ein Regiment aus einem Entwurf aus.</p>
                )}
                {armies.map((army) => (
                    <div key={army.id} className="mt-2 border border-[#3a2c1c] p-2">
                        <div className="flex flex-wrap items-baseline gap-2">
                            <b>{army.name}</b>
                            <span className="text-sm">
                                {army.men} · Stärke {army.strength} · {army.status}
                            </span>
                            {army.field && (
                                <button type="button" className="btn-small" data-n="open" data-a={army.field}>
                                    Zum Feld
                                </button>
                            )}
                        </div>
                        <Regiments regiments={army.regiments} />
                        {army.fuel && <p className="text-sm">{army.fuel}</p>}
                        <div className="flex flex-wrap gap-1">
                            {(army.landing ?? []).map((landing) => (
                                <button
                                    key={landing.argument}
                                    type="button"
                                    className="btn-small disabled:opacity-50"
                                    data-n="lklanden"
                                    data-a={landing.argument}
                                    disabled={!landing.enabled}
                                    title={landing.note}
                                >
                                    {landing.label}
                                </button>
                            ))}
                        </div>
                    </div>
                ))}
            </section>
            <section className="mt-3">
                <h3 className="text-xs tracking-wide opacity-80">ENTWÜRFE</h3>
                {designs.map((design) => (
                    <div key={design.id} className="mt-2">
                        <b>{design.name}</b>
                        <small className="block opacity-80">
                            {design.parts} · {design.price}
                        </small>
                        <div className="flex flex-wrap gap-1">
                            {design.raise.map((raise) => (
                                <button
                                    key={raise.argument}
                                    type="button"
                                    className="btn-small disabled:opacity-50"
                                    data-n="lkausheben"
                                    data-a={raise.argument}
                                    disabled={!raise.enabled}
                                >
                                    {raise.label}
                                </button>
                            ))}
                        </div>
                    </div>
                ))}
            </section>
            <Designer builder={view.builder as Builder} />
            {reports.length > 0 && (
                <section className="mt-3">
                    <h3 className="text-xs tracking-wide opacity-80">FELDBERICHTE</h3>
                    {reports.map((report) => (
                        <p key={report} className="text-sm">
                            {report}
                        </p>
                    ))}
                </section>
            )}
        </div>
    );
}

function Field({ view }: { view: WindowView }) {
    const [selected, setSelected] = useState<number | null>(null);
    const reports = (view.reports as string[] | undefined) ?? [];
    if (!view.open) {
        return (
            <div>
                <p>{view.status as string}</p>
                {reports.map((report) => (
                    <p key={report} className="text-sm">
                        {report}
                    </p>
                ))}
            </div>
        );
    }
    const width = view.width as number;
    const hexes = (view.hexes as Hex[] | undefined) ?? [];
    const armies = (view.armies as ArmyView[] | undefined) ?? [];
    const stances = (view.stances as Stance[] | undefined) ?? [];
    const tactics = (view.tactics as Tactic[] | undefined) ?? [];
    const chosen = armies.find((army) => army.mine && army.id === selected);
    const reach = new Map((chosen?.reach ?? []).map((spot) => [spot.hex, spot.steps]));
    const targets = new Map((chosen?.targets ?? []).map((target) => [target.id, target.window]));
    const rows: Hex[][] = [];
    hexes.forEach((hex, index) => {
        if (index % width === 0) rows.push([]);
        rows[rows.length - 1]!.push(hex);
    });
    const ownArmies = armies.filter((army) => army.mine);
    return (
        <div>
            <p className="text-sm">{view.status as string}</p>
            <div
                role="group"
                aria-label="Hexfeld des Feldzugs"
                data-karte="hex"
                className="mt-2 inline-block bg-[#120d09] p-2"
                style={{ ['--hex' as string]: '44px' }}
            >
                {rows.map((row, rowIndex) => (
                    <div
                        key={row[0]?.hex ?? rowIndex}
                        className="flex"
                        style={{
                            marginLeft: (rowIndex & 1) === 1 ? 'calc(var(--hex) / 2)' : undefined,
                            marginTop: rowIndex === 0 ? undefined : 'calc(var(--hex) * -0.29)',
                        }}
                    >
                        {row.map((cell) => {
                            const army = armies.find((entry) => entry.hex === cell.hex);
                            const steps = reach.get(cell.hex);
                            const target = army ? targets.get(army.id) : undefined;
                            return (
                                <div
                                    key={cell.hex}
                                    className="relative"
                                    style={{
                                        width: 'var(--hex)',
                                        height: 'calc(var(--hex) * 1.1547)',
                                    }}
                                >
                                    <button
                                        type="button"
                                        className="absolute inset-0"
                                        style={{
                                            clipPath: HEX_SHAPE,
                                            background: TERRAIN_FILL[cell.terrain],
                                            outline: steps === undefined ? undefined : '2px solid #e9c46a',
                                            outlineOffset: '-4px',
                                        }}
                                        title={`${cell.label}: ${cell.effect}`}
                                        aria-label={`${cell.label}${steps === undefined ? '' : `, ${steps} Schritte`}`}
                                        data-terrain={cell.terrain}
                                        data-n={steps === undefined || !chosen ? undefined : 'lkzug'}
                                        data-a={steps === undefined || !chosen ? undefined : `${chosen.id}/${cell.hex}`}
                                        data-reach={steps}
                                    />
                                    {army && (
                                        <button
                                            type="button"
                                            className="absolute inset-[18%] rounded-full border text-xs"
                                            style={{
                                                borderColor: army.mine ? '#e9c46a' : '#e0604a',
                                                borderWidth: army.id === selected ? '3px' : '1px',
                                                background: '#17100a',
                                                color: army.mine ? '#e9c46a' : '#e0604a',
                                            }}
                                            aria-label={`${army.name}: ${army.men}`}
                                            aria-pressed={army.mine ? army.id === selected : undefined}
                                            title={`${army.name}: ${army.men}`}
                                            data-n={target ? 'open' : undefined}
                                            data-a={target}
                                            onClick={
                                                army.mine
                                                    ? () => setSelected(army.id === selected ? null : army.id)
                                                    : undefined
                                            }
                                        >
                                            {army.mine ? army.id : '✕'}
                                        </button>
                                    )}
                                </div>
                            );
                        })}
                    </div>
                ))}
            </div>
            <p className="mt-1 text-sm">
                {chosen
                    ? targets.size > 0
                        ? 'Ein Feind ist in Reichweite: ein Klick auf ihn öffnet die Schlacht.'
                        : 'Markierte Felder erreicht die Armee in diesem Zug.'
                    : 'Wähle eine eigene Armee auf dem Feld.'}
            </p>
            {ownArmies.map((army) => (
                <div key={army.id} className="mt-2 border border-[#3a2c1c] p-2">
                    <div className="flex flex-wrap items-baseline gap-2">
                        <b>{army.name}</b>
                        <span className="text-sm">
                            {army.men} · Stärke {army.strength} · noch {army.steps} Schritte
                        </span>
                    </div>
                    <Regiments regiments={army.regiments} />
                    <div className="mt-1 flex flex-wrap items-center gap-1" role="group" aria-label="Haltung">
                        <span className="text-sm">Haltung:</span>
                        {stances.map((stance) => (
                            <button
                                key={stance.code}
                                type="button"
                                className="btn-small disabled:opacity-50"
                                aria-pressed={army.stance === stance.code}
                                data-n="lkhaltung"
                                data-a={`${army.id}/${stance.code}`}
                                disabled={army.acted}
                                title={`${stance.steps} Schritte je Zug`}
                            >
                                {stance.label}
                            </button>
                        ))}
                    </div>
                    <div
                        className="mt-1 flex flex-wrap items-center gap-1"
                        role="group"
                        aria-label="Antwort auf einen Angriff"
                    >
                        <span className="text-sm">Antwort auf Angriff:</span>
                        {tactics.map((tactic) => (
                            <button
                                key={tactic.code}
                                type="button"
                                className="btn-small"
                                aria-pressed={army.tacticCode === tactic.code}
                                data-n="lktaktik"
                                data-a={`${army.id}/${tactic.code}`}
                                title={tactic.effect}
                            >
                                {tactic.label}
                            </button>
                        ))}
                    </div>
                </div>
            ))}
            {armies
                .filter((army) => !army.mine)
                .map((army) => (
                    <p key={army.id} className="mt-1 text-sm">
                        {army.name}: {army.men}, Stärke {army.strength}
                    </p>
                ))}
            <h3 className="mt-3 text-xs tracking-wide opacity-80">FELDBERICHT</h3>
            {reports.length === 0 && <p className="text-sm">Noch keine Schlacht.</p>}
            {reports.map((report) => (
                <p key={report} className="text-sm">
                    {report}
                </p>
            ))}
        </div>
    );
}

interface Option {
    code: string;
    label: string;
    effect: string;
    forecast: string;
}

interface SupportChoice {
    code: string;
    label: string;
    enabled: boolean;
}

function Battle({ view }: { view: WindowView }) {
    const report = view.report as string | null | undefined;
    if (!view.possible) {
        return (
            <div>
                <h3 className="text-xs tracking-wide opacity-80">FELDBERICHT</h3>
                <p>{report ?? 'Diese Schlacht ist nicht möglich.'}</p>
            </div>
        );
    }
    const options = (view.options as Option[] | undefined) ?? [];
    const supports = (view.supports as SupportChoice[] | undefined) ?? [];
    return (
        <div>
            <h3 className="text-xs tracking-wide opacity-80">Kräfteverhältnis</h3>
            <p>{view.balance as string}</p>
            <p className="text-sm">{view.terrain as string}</p>
            <p className="text-sm">{view.recon as string}</p>
            <p className="text-sm">{view.points as string}</p>
            <h3 className="mt-3 text-xs tracking-wide opacity-80">TAKTIK</h3>
            <ul>
                {options.map((option) => (
                    <li key={option.code} className="mt-2">
                        <b>{option.label}</b>
                        <small className="block opacity-80">{option.effect}</small>
                        <small className="block">Ausgang: {option.forecast}</small>
                        <div className="flex flex-wrap gap-1">
                            {supports.map((support) => (
                                <button
                                    key={support.code}
                                    type="button"
                                    className="btn-small disabled:opacity-50"
                                    data-n="lkangriff"
                                    data-a={`${option.code}:${support.code}`}
                                    disabled={!support.enabled}
                                >
                                    {support.code === 'kein' ? `${option.label}: angreifen` : support.label}
                                </button>
                            ))}
                        </div>
                    </li>
                ))}
            </ul>
            {report && <p className="mt-2 text-sm">Letzte Schlacht: {report}</p>}
        </div>
    );
}

const titled = (fallback: string) => (_key: string, view: WindowView | null) =>
    typeof view?.title === 'string' ? view.title : fallback;

export const groundWindows: WindowDef[] = [
    {
        key: 'landkrieg',
        title: titled('Bodenkrieg'),
        render: (view) => <Overview view={view} />,
    },
    {
        key: 'landkrieg:feld:',
        prefix: true,
        title: titled('Feldzug'),
        render: (view, _shell, key) => <Field key={key} view={view} />,
    },
    {
        key: 'feldschlacht:',
        prefix: true,
        title: titled('Schlacht'),
        render: (view) => <Battle view={view} />,
    },
];
