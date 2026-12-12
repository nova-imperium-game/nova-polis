// The kartenfilter below the map (the `#tr` of the study): a button opens
// the presets and one row per filter; a row switches what the map shows.
// The map itself stays as it is (okf/architecture/map.md).
import { FILTERS, filterStore, isShown, PRESETS, toggled, useFilters, withPreset } from './filters';

export function Kartenfilter() {
    const state = useFilters();
    const hidden = FILTERS.filter((filter) => !isShown(filter, state)).length;
    return (
        <div data-kartenfilter="" className="flex flex-col gap-1">
            <button
                type="button"
                aria-expanded={state.open}
                className="min-h-11 rounded border border-[#c9a227]/40 px-3 text-left"
                onClick={() => filterStore.set({ ...state, open: !state.open })}
            >
                Kartenfilter{hidden ? ` · ${hidden} aus` : ''} {state.open ? '▴' : '▾'}
            </button>
            {state.open && (
                <div className="flex flex-col gap-1 rounded border border-[#c9a227]/20 p-2">
                    <div className="flex flex-wrap gap-1" role="group" aria-label="Voreinstellungen">
                        {PRESETS.map(([preset, label]) => (
                            <button
                                key={preset}
                                type="button"
                                aria-pressed={state.preset === preset}
                                className="btn-small"
                                onClick={() => filterStore.set(withPreset(state, preset))}
                            >
                                {label}
                            </button>
                        ))}
                    </div>
                    {FILTERS.map((filter) => (
                        <button
                            key={filter.key}
                            type="button"
                            data-filter={filter.key}
                            aria-pressed={isShown(filter, state)}
                            className="flex min-h-11 flex-col rounded px-2 text-left aria-pressed:bg-[#c9a227]/15"
                            onClick={() => filterStore.set(toggled(state, filter))}
                        >
                            <b>
                                {isShown(filter, state) ? '◉' : '○'} {filter.label}
                            </b>
                            <span className="text-sm opacity-80">{filter.hint}</span>
                        </button>
                    ))}
                </div>
            )}
        </div>
    );
}
