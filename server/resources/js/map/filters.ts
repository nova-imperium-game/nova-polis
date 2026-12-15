// The kartenfilter (okf/architecture/map.md, „Kartenfilter“): what the map
// shows of the marks of the systems, switched per device and kept in
// localStorage. A system adds its filters with one line in FILTERS; a filter
// names the kinds of marks it hides and the presets it belongs to.
import { useSyncExternalStore } from 'react';
import { tradeFilters } from '../windows/Handel';

/** One row of the kartenfilter. */
export interface MapFilter {
    key: string;
    label: string;
    /** One line on what it shows. */
    hint: string;
    /** The kinds of marks (`polis_core::chart::Kind::Mark`) it shows. */
    kinds: string[];
    /** Whether it is on before the player chose. */
    shownAtFirst: boolean;
    /** The presets that switch it on. */
    presets: Preset[];
}

export type Preset = 'handel' | 'krieg' | 'reich';

/** The presets: each shows its filters and hides the others. */
export const PRESETS: [Preset, string][] = [
    ['handel', 'Handel'],
    ['krieg', 'Krieg'],
    ['reich', 'Reich'],
];

/** Every filter of the map: one line per system. */
export const FILTERS: MapFilter[] = [...tradeFilters];

export interface FilterState {
    open: boolean;
    preset: Preset | null;
    /** Filters switched on or off by the player, by key. */
    chosen: Record<string, boolean>;
}

const STORE_KEY = 'polis.kartenfilter';
const DEFAULTS: FilterState = { open: false, preset: null, chosen: {} };

let current: FilterState = read();
const listeners = new Set<() => void>();

function read(): FilterState {
    if (typeof localStorage === 'undefined') return DEFAULTS;
    try {
        return {
            ...DEFAULTS,
            ...(JSON.parse(localStorage.getItem(STORE_KEY) ?? '{}') as Partial<FilterState>),
        };
    } catch {
        return DEFAULTS;
    }
}

function write(next: FilterState): void {
    current = next;
    if (typeof localStorage !== 'undefined') localStorage.setItem(STORE_KEY, JSON.stringify(next));
    for (const listener of listeners) listener();
}

/** Whether a filter is on. */
export function isShown(filter: MapFilter, state: FilterState): boolean {
    return state.chosen[filter.key] ?? filter.shownAtFirst;
}

/** The kinds of marks the map hides now. */
export function hiddenKinds(state: FilterState, filters: MapFilter[] = FILTERS): Set<string> {
    const hidden = new Set<string>();
    for (const filter of filters) if (!isShown(filter, state)) for (const kind of filter.kinds) hidden.add(kind);
    return hidden;
}

/** The state after a preset: its filters on, every other one off. */
export function withPreset(state: FilterState, preset: Preset, filters: MapFilter[] = FILTERS): FilterState {
    const chosen: Record<string, boolean> = {};
    for (const filter of filters) chosen[filter.key] = filter.presets.includes(preset);
    return { ...state, preset, chosen };
}

/** The state after switching one filter. */
export function toggled(state: FilterState, filter: MapFilter): FilterState {
    return {
        ...state,
        preset: null,
        chosen: { ...state.chosen, [filter.key]: !isShown(filter, state) },
    };
}

export const filterStore = {
    get: (): FilterState => current,
    set: write,
    subscribe: (listener: () => void): (() => void) => {
        listeners.add(listener);
        return () => listeners.delete(listener);
    },
};

export function useFilters(): FilterState {
    return useSyncExternalStore(filterStore.subscribe, filterStore.get, filterStore.get);
}
