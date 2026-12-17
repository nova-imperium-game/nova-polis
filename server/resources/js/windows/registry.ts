// Every window of the game. A system registers its windows in its own file
// of this folder: an exported array of `WindowDef` whose name ends with
// `Windows`. The register finds them by a scan of the folder, so two systems
// touch no common line (#173, okf/architecture/shell.md).
import type { WindowDef } from './types';

const modules = import.meta.glob<Record<string, unknown>>(['./*.tsx'], { eager: true });

/** The windows of every file, sorted by file and export. */
export const WINDOWS: WindowDef[] = Object.keys(modules)
    .sort()
    .flatMap((file) =>
        Object.keys(modules[file] ?? {})
            .filter((name) => name.endsWith('Windows'))
            .sort()
            .flatMap((name) => modules[file]?.[name] as WindowDef[]),
    );

const keys = WINDOWS.map((window) => `${window.prefix ? 'prefix' : 'exact'} ${window.key}`);
const twice = keys.filter((key, index) => keys.indexOf(key) !== index);
if (twice.length) throw new Error(`Windows registered twice: ${twice.join(', ')}`);

/** The window registered for a key: exact, else the longest prefix. */
export function findWindow(key: string): WindowDef | undefined {
    const exact = WINDOWS.find((window) => !window.prefix && window.key === key);
    if (exact) return exact;
    return WINDOWS.filter((window) => window.prefix && key.startsWith(window.key)).sort(
        (left, right) => right.key.length - left.key.length,
    )[0];
}
