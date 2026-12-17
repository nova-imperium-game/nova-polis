// The menu (the study's `#menu-b` and `.menu`): the groups of windows and,
// once the universe is built, the list of the player's worlds.
import { useEffect, useState } from 'react';
import type { MenuState } from './stages';
import { WorldRows } from '../windows/Welt';
import { MENU } from './menu';

type Rows = Parameters<typeof WorldRows>[0]['rows'];

/** The study's column „Welten“: the capital and the worlds with an alert. */
function Worlds() {
    const [rows, setRows] = useState<Rows>([]);
    useEffect(() => {
        let current = true;
        fetch('/fenster/welten', { headers: { Accept: 'application/json' } })
            .then(async (response) => {
                if (current && response.ok) setRows(((await response.json()) as { menu: Rows }).menu);
            })
            .catch(() => undefined);
        return () => {
            current = false;
        };
    }, []);
    if (!rows.length) return null;
    return (
        <div className="sm:col-span-3">
            <h4 className="text-xs tracking-wide">WELTEN</h4>
            <WorldRows rows={rows} />
        </div>
    );
}

export function Menu({ state }: { state?: MenuState | null }) {
    const [told, setTold] = useState('');
    const shown = (key: string) => state?.entries.find((entry) => entry.key === key);
    return (
        <nav
            aria-label="Menü"
            data-menu-panel
            className="menu grid gap-4 border border-[#c9a227]/40 p-3 sm:grid-cols-3"
        >
            {(!shown('welten') || shown('welten')?.state === 'open') && <Worlds />}
            {MENU.map((group) => (
                <div key={group.title} hidden={!group.entries.some((entry) => shown(entry.key)?.state !== 'hidden')}>
                    <h4 className="text-xs tracking-wide">{group.title.toUpperCase()}</h4>
                    <ul>
                        {group.entries.map((entry) => {
                            const known = shown(entry.key);
                            if (known?.state === 'hidden') return null;
                            if (known?.state === 'locked') {
                                const reason = known.reason ?? '';
                                return (
                                    <li key={entry.key}>
                                        <button
                                            type="button"
                                            className="text-left opacity-50"
                                            data-open={entry.key}
                                            aria-disabled="true"
                                            title={reason}
                                            onClick={() => setTold(`${entry.title}: ${reason}`)}
                                        >
                                            <b>{entry.title}</b>
                                            <small className="block opacity-70">{reason}</small>
                                        </button>
                                    </li>
                                );
                            }
                            return (
                                <li key={entry.key}>
                                    <button
                                        type="button"
                                        className="text-left"
                                        data-open={entry.key}
                                        data-n="open"
                                        data-a={entry.key}
                                    >
                                        <b>{entry.title}</b>
                                        <small className="block opacity-70">{entry.hint}</small>
                                    </button>
                                </li>
                            );
                        })}
                    </ul>
                </div>
            ))}
            {told && (
                <p role="status" className="sm:col-span-3">
                    {told}
                </p>
            )}
        </nav>
    );
}
