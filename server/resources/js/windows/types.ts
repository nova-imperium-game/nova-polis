// A window of a system, registered in ./registry.ts.
import type { ReactNode } from 'react';
import type { Shell } from '../shell/ShellContext';

/** What the server sent for a window (GET /fenster/{key}). */
export type WindowView = Record<string, unknown>;

/** A window: the key of the study (or a prefix such as `world:`), its title
 * and how its view is drawn. Actions are elements with `data-n`/`data-a`. */
export interface WindowDef {
    key: string;
    prefix?: boolean;
    /** Drawn from what the page already has; no request to the server. */
    local?: boolean;
    title: (key: string, view: WindowView | null) => string;
    render: (view: WindowView, shell: Shell, key: string) => ReactNode;
}
