// The quick menu of the map (okf/architecture/map.md, study §27): a right
// click or a long press on a target shows the rows of the card „Was kann ich
// hier tun?“ at the pointer, with the digits 1 to 9 as keys. The rows come
// from the same view as the window `auswahl`; a click on a row runs through
// the shell like a button of a window (`data-n`, `data-a`, `data-w`).
import { useEffect, useState } from 'react';
import { useShell } from '../shell/ShellContext';
import { SELECTION } from './selection';

/** One action of the card, as the server sends it (server/src/game/map.rs). */
export interface CardAction {
    n: string;
    a: string;
    label: string;
    detail?: string;
    lock?: string;
    main: boolean;
}

/** Where the menu opens and for which target. */
export interface MenuAt {
    target: string;
    /** The pointer in the viewport (the menu is fixed) and on the page. */
    clientX: number;
    clientY: number;
    pageX: number;
    pageY: number;
}

/** The first nine rows have a digit key. */
const DIGITS = 9;

function useActions(target: string, version: number): CardAction[] | null {
    const [actions, setActions] = useState<CardAction[] | null>(null);
    useEffect(() => {
        let current = true;
        fetch(`/fenster/${SELECTION}?a=${encodeURIComponent(target)}`, { headers: { Accept: 'application/json' } })
            .then(async (response) => {
                if (!current) return;
                const view = response.ok ? ((await response.json()) as { actions?: CardAction[] }) : null;
                setActions(view?.actions ?? []);
            })
            .catch(() => current && setActions([]));
        return () => {
            current = false;
        };
    }, [target, version]);
    return actions;
}

export function Schnellmenue({ at, onClose }: { at: MenuAt; onClose: () => void }) {
    const shell = useShell();
    const actions = useActions(at.target, shell.version);
    useEffect(() => {
        const onKey = (event: KeyboardEvent) => {
            if (event.key === 'Escape') {
                event.preventDefault();
                onClose();
                return;
            }
            if (!/^[1-9]$/.test(event.key)) return;
            const action = actions?.[Number(event.key) - 1];
            event.preventDefault();
            if (!action || action.lock) return;
            shell.act(SELECTION, action.n, action.a);
            onClose();
        };
        // a click anywhere outside the menu closes it
        const onDown = (event: PointerEvent) => {
            if (!(event.target instanceof Element) || !event.target.closest('[data-kartenmenue]')) onClose();
        };
        document.addEventListener('keydown', onKey);
        document.addEventListener('pointerdown', onDown);
        return () => {
            document.removeEventListener('keydown', onKey);
            document.removeEventListener('pointerdown', onDown);
        };
    }, [actions, onClose, shell]);
    // the menu shows once its rows are there, so a digit never meets an empty list
    if (actions === null) return null;
    return (
        <div
            role="menu"
            aria-label="Schnellaktionen"
            data-kartenmenue=""
            data-x={Math.round(at.pageX)}
            data-y={Math.round(at.pageY)}
            style={{ position: 'fixed', left: at.clientX, top: at.clientY }}
            className="z-50 flex min-w-48 flex-col border border-[var(--map-label-own)]/40 bg-black p-1"
        >
            {actions.length === 0 && <p className="px-2 py-1">Hier gibt es nichts zu tun.</p>}
            {actions.slice(0, DIGITS).map((action, index) => (
                <button
                    key={`${action.n}:${action.a}`}
                    type="button"
                    role="menuitem"
                    className="btn-small text-left"
                    data-n={action.n}
                    data-a={action.a}
                    data-w={SELECTION}
                    data-haupt={action.main ? 'true' : undefined}
                    disabled={action.lock !== undefined}
                    aria-disabled={action.lock !== undefined ? 'true' : undefined}
                    onClick={onClose}
                >
                    {index + 1} {action.label}
                    {action.lock !== undefined && <span className="block text-sm">{action.lock}</span>}
                </button>
            ))}
        </div>
    );
}
