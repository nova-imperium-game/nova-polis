// Every window of the game. A system adds its windows with one line: the
// array exported by its own file in this folder (okf/architecture/shell.md).
import { chronicleWindows } from './Chronik';
import { groundWindows } from './Bodenkrieg';
import { guildWindows, missionWindows } from './Gilde';
import { intelWindows } from './Aufklaerung';
import { fleetWindows } from './Flotten';
import { houseWindows } from './Haeuser';
import { mapWindows } from './Karte';
import { tradeWindows } from './Handel';
import { accountWindows } from './Konto';
import { coreWindows } from './Kern';
import { battleWindows } from './Schlacht';
import { politicsWindows } from './Politik';
import { researchWindows } from './Forschung';
import { socialWindows } from './Soziales';
import { gateWindows } from './Tore';
import type { WindowDef } from './types';
import { worldWindows } from './Welt';

export const WINDOWS: WindowDef[] = [
    ...coreWindows,
    ...mapWindows,
    ...worldWindows,
    ...accountWindows,
    ...groundWindows,
    ...politicsWindows,
    ...tradeWindows,
    ...missionWindows,
    ...guildWindows,
    ...intelWindows,
    ...researchWindows,
    ...houseWindows,
    ...gateWindows,
    ...fleetWindows,
    ...battleWindows,
    ...socialWindows,
    ...chronicleWindows,
];

/** The window registered for a key: exact, else the longest prefix. */
export function findWindow(key: string): WindowDef | undefined {
    const exact = WINDOWS.find((window) => !window.prefix && window.key === key);
    if (exact) return exact;
    return WINDOWS.filter((window) => window.prefix && key.startsWith(window.key)).sort(
        (left, right) => right.key.length - left.key.length,
    )[0];
}
