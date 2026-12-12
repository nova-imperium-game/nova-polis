// The stable handles of the game are the ones of the study: an element with
// `data-n` (what) and `data-a` (on what) is an action (okf/architecture/shell.md).
// A handler here opens a window; every other name is sent to the window it
// sits in, whose system turns it into a command on the server.
import type { Shell } from './ShellContext';
import { soundAction } from './sound';

type Handler = (argument: string, shell: Shell) => void;

/** Names the shell handles itself, by `data-n`. */
export const HANDLERS: Record<string, Handler> = {
    // A window by key (the study's `open`).
    open: (argument, shell) => shell.open(argument),
    // A world from the list of worlds: `<world>:<tab>` (the study's `p6wgo`).
    p6wgo: (argument, shell) => shell.open(`world:${argument}`),
    // The window of a notice in the band (the study's `lgo`).
    lgo: (argument, shell) => shell.open(argument),
    // The sheet of the band as a window of its own (the study's `ldet`).
    ldet: (_arg, shell) => shell.open('lage'),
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
    const name = element.dataset.n ?? '';
    const argument = element.dataset.a ?? '';
    const handler = HANDLERS[name];
    if (handler) {
        handler(argument, shell);
        return true;
    }
    const frame = element.closest<HTMLElement>('[data-window]');
    if (!frame?.dataset.window) return false;
    shell.act(frame.dataset.window, name, argument);
    return true;
}
