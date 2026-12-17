// The stable handles of the game are the ones of the study: an element with
// `data-n` (what) and `data-a` (on what) is an action (okf/architecture/shell.md).
// A handler here opens a window; every other name is sent to the window it
// sits in, whose system turns it into a command on the server.
import { showOnMap } from '../map/Karte';
import type { Shell } from './ShellContext';
import { soundAction } from './sound';

type Handler = (argument: string, shell: Shell) => void;

/** Names the shell handles itself, by `data-n`. */
export const HANDLERS: Record<string, Handler> = {
    // A window by key (the study's `open`).
    open: (argument, shell) => shell.open(argument),
    // The next good step of the Kommando or of the strip: its window.
    nextstep: (argument, shell) => shell.open(argument),
    // A world from the list of worlds: `<world>:<tab>` (the study's `p6wgo`).
    p6wgo: (argument, shell) => shell.open(`world:${argument}`),
    // The window of a notice in the band (the study's `lgo`).
    lgo: (argument, shell) => shell.open(argument),
    // A decision or a detail in its own window, e.g. `mis:eis`, `ruf:1` or a law with every consequence (the study's `dtopen`).
    dtopen: (argument, shell) => shell.open(argument),
    // A target of the map in the window `auswahl`: `<art>:<path>`, e.g. `sys:1:39`.
    zeige: (argument, shell) => shell.open('auswahl', argument),
    // The sheet of the band as a window of its own (the study's `ldet`).
    ldet: (_arg, shell) => shell.open('lage'),
    // A thing of a window in the selection window of the map, e.g. `tor:3:1:12`.
    sel: (argument, shell) => shell.open('auswahl', argument),
    // A thing of a window on the map, e.g. `strom:1-2`.
    zeigen: (argument) => showOnMap(argument),
    // Attack a world `g:s:p` (the study's `z45att`), window of the fleets.
    z45att: (argument, shell) => shell.open(`angriff:${argument}`),
    // Besiege a world `g:s:p` (the study's `zlbel`), window of the fleets.
    zlbel: (argument, shell) => shell.open(`belagern:${argument}`),
    // The sound of this device (the study's `ton`); it stays on the device.
    ton: (argument) => soundAction(argument),
};

/** Runs the action of a clicked element with `data-n`; true when handled. */
export function runAction(target: Element, shell: Shell): boolean {
    const element = target.closest<HTMLElement>('[data-n]');
    if (!element || (element as HTMLButtonElement).disabled) return false;
    // A choice inside a window (`data-local`) is the window's own business.
    if (element.dataset.local !== undefined) return false;
    const name = element.dataset.n ?? '';
    const argument = element.dataset.a ?? '';
    const handler = HANDLERS[name];
    if (handler) {
        handler(argument, shell);
        return true;
    }
    // A button outside a window (a row of the band) names its window itself.
    const windowKey = element.dataset.w ?? element.closest<HTMLElement>('[data-window]')?.dataset.window;
    if (!windowKey) return false;
    shell.act(windowKey, name, argument);
    return true;
}
