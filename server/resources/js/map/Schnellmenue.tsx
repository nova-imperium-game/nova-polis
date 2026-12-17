// The quick menu of the map (okf/architecture/map.md, study §27): a right
// click or a long press on a target shows the rows of the card „Was kann ich
// hier tun?“ at the pointer, with the digits 1 to 9 as keys. The rows come
// from the same view as the window `auswahl`; a click on a row runs through
// the shell like a button of a window (`data-n`, `data-a`, `data-w`).
import { useEffect, useRef, useState } from 'react';
import { useShell } from '../shell/ShellContext';
import { SELECTION, type CardAction } from './selection';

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
                if (current) setActions(view?.actions ?? []);
            })
            .catch(() => current && setActions([]));
        return () => {
            current = false;
        };
    }, [target, version]);
    return actions;
}

/** `refocus` is true when the keyboard closed the menu or a row was chosen. */
export function Schnellmenue({ at, onClose }: { at: MenuAt; onClose: (refocus: boolean) => void }) {
    const shell = useShell();
    const actions = useActions(at.target, shell.version);
    const menuRef = useRef<HTMLDivElement>(null);
    useEffect(() => {
        const onKey = (event: KeyboardEvent) => {
            // digits typed into a field of the page stay there
            if (event.target instanceof Element && event.target.closest('input, textarea, select, [contenteditable]'))
                return;
            if (event.key === 'Escape') {
                event.preventDefault();
                onClose(true);
                return;
            }
            if (!/^[1-9]$/.test(event.key)) return;
            event.preventDefault();
            // a click on the row runs it like a click by hand: through the
            // shell, with its own handlers (`open`, `zeige`, …)
            const item =
                menuRef.current?.querySelectorAll<HTMLButtonElement>('[role="menuitem"]')[Number(event.key) - 1];
            if (item && !item.disabled) item.click();
        };
        // a click anywhere outside the menu closes it
        const onDown = (event: PointerEvent) => {
            if (!(event.target instanceof Element) || !event.target.closest('[data-kartenmenue]')) onClose(false);
        };
        document.addEventListener('keydown', onKey);
        document.addEventListener('pointerdown', onDown);
        return () => {
            document.removeEventListener('keydown', onKey);
            document.removeEventListener('pointerdown', onDown);
        };
    }, [onClose]);
    // the menu shows once its rows are there, so a digit never meets an empty list
    if (actions === null) return null;
    return (
        <div
            ref={menuRef}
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
                    onClick={() => onClose(true)}
                >
                    {index + 1} {action.label}
                    {action.lock !== undefined && <span className="block text-sm">{action.lock}</span>}
                </button>
            ))}
        </div>
    );
}
