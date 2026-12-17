// What a window or the map may ask of the shell: open or close a window, and
// send an action of a window to the server (POST /handeln).
import { createContext, useContext } from 'react';
import type { Notice } from './notices';

/** An open window: its key (as in the study) and an optional argument. */
export interface OpenWindow {
    key: string;
    arg?: string;
}

/** The handle of the shell. */
export interface Shell {
    open: (key: string, arg?: string) => void;
    close: (key: string) => void;
    act: (key: string, name: string, arg: string) => void;
    /** Counts up whenever the round changed, so windows reload their view. */
    version: number;
    /** The notices of the band, for windows that show them. */
    notices: Notice[];
    /** The keys of the windows open right now. */
    windows: string[];
}

const noop = () => undefined;

export const ShellContext = createContext<Shell>({
    open: noop,
    close: noop,
    act: noop,
    version: 0,
    notices: [],
    windows: [],
});

/** The shell around the current component. */
export function useShell(): Shell {
    return useContext(ShellContext);
}
