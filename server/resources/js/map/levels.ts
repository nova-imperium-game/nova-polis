// The detail table of the map: from which size of its parent on a layer
// appears, where it is fully there and until which size it is a target
// (L-24). `collect` and the drawers read this one table.
import { fullPx, type Numbers } from './scene.ts';

export interface DetailRow {
    kind: 'gal' | 'sys' | 'planet';
    appearsAtParentPx: number;
    fullAtParentPx: number;
    clickableUntilPx: number;
}

export function detailTable(numbers: Numbers): DetailRow[] {
    const reveal = numbers.get('reveal_px');
    const full = fullPx(numbers);
    const hide = numbers.get('hide_px');
    return [
        { kind: 'gal', appearsAtParentPx: 0, fullAtParentPx: 0, clickableUntilPx: hide },
        { kind: 'sys', appearsAtParentPx: reveal, fullAtParentPx: full, clickableUntilPx: hide },
        { kind: 'planet', appearsAtParentPx: reveal, fullAtParentPx: full, clickableUntilPx: hide },
    ];
}
