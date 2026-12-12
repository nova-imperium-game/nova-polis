// One open window (the study's `#wins > *`): its title, a close button and
// the view the server sends for it (GET /fenster/{key}).
import { useEffect, useState } from 'react';
import { menuTitle } from './menu';
import { useShell, type OpenWindow } from './ShellContext';
import { findWindow } from '../windows/registry';
import type { WindowView } from '../windows/types';

type Loaded = { state: 'loading' } | { state: 'missing' } | { state: 'ready'; view: WindowView };

function useView(window: OpenWindow, local: boolean, version: number): Loaded {
    const [loaded, setLoaded] = useState<Loaded>({ state: 'loading' });
    useEffect(() => {
        if (local) {
            setLoaded({ state: 'ready', view: {} });
            return;
        }
        let current = true;
        const query = window.arg ? `?a=${encodeURIComponent(window.arg)}` : '';
        fetch(`/fenster/${encodeURIComponent(window.key)}${query}`, { headers: { Accept: 'application/json' } })
            .then(async (response) => {
                if (!current) return;
                if (!response.ok) setLoaded({ state: 'missing' });
                else setLoaded({ state: 'ready', view: (await response.json()) as WindowView });
            })
            .catch(() => current && setLoaded({ state: 'missing' }));
        return () => {
            current = false;
        };
    }, [window.key, window.arg, local, version]);
    return loaded;
}

export function WindowFrame({ window }: { window: OpenWindow }) {
    const shell = useShell();
    const definition = findWindow(window.key);
    const loaded = useView(window, definition?.local ?? false, shell.version);
    const view = loaded.state === 'ready' ? loaded.view : null;
    const title = definition ? definition.title(window.key, view) : menuTitle(window.key);
    return (
        <section
            data-window={window.key}
            aria-label={title}
            className="mt-4 border border-[#c9a227]/40 bg-[#11141b] p-3"
        >
            <header className="flex items-center justify-between">
                <h2 className="text-xl">{title}</h2>
                <button
                    type="button"
                    className="btn-small"
                    aria-label="Schließen"
                    onClick={() => shell.close(window.key)}
                >
                    ×
                </button>
            </header>
            {!definition || loaded.state === 'missing' ? (
                <p className="mt-2">Dieses Fenster ist noch nicht gebaut.</p>
            ) : loaded.state === 'loading' ? (
                <p className="mt-2">Lädt …</p>
            ) : (
                <div className="mt-2">{definition.render(loaded.view, shell, window.key)}</div>
            )}
        </section>
    );
}
