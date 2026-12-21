// The frame of the game (okf/architecture/shell.md): header with the menu
// button, the band „Braucht dich“, the slot of the map and the open windows.
// Clicks on elements with `data-n` run through ./actions.ts.
import { router } from '@inertiajs/react';
import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { runAction } from './actions';
import { Band } from './Band';
import { Menu } from './Menu';
import type { Notice } from './notices';
import type { MenuState, NextStep } from './stages';
import { ShellContext, type OpenWindow, type Shell as ShellHandle } from './ShellContext';
import { WindowFrame } from './WindowFrame';

/** The window of the Kommando; it shows the next step itself. */
const COMMAND = 'cmd';

/** The next good step above the windows, until the Kommando shows it. */
function NextStrip({ step }: { step: NextStep }) {
    return (
        <p className="mt-2 flex flex-wrap items-center gap-2">
            <span>
                {step.what}
                <small className="block opacity-80">{step.reason}</small>
            </span>
            <button type="button" className="btn-small" data-n="nextstep" data-a={step.window} data-next-step>
                Öffnen
            </button>
        </p>
    );
}

interface Props {
    notices: Notice[];
    menu?: MenuState | null;
    step?: NextStep | null;
    header: ReactNode;
    /** The map, once it is built (thread „Karte“). */
    map?: ReactNode;
    children?: ReactNode;
    /** A game master looks at a realm: it may open and move, not act (#168). */
    readOnly?: boolean;
}

export function Shell({ notices, menu, step, header, map, children, readOnly = false }: Props) {
    const [windows, setWindows] = useState<OpenWindow[]>([]);
    const [menuOpen, setMenuOpen] = useState(false);
    const [version, setVersion] = useState(0);
    const first = useRef(true);
    useEffect(() => {
        if (first.current) {
            first.current = false;
            return;
        }
        setVersion((count) => count + 1);
    }, [notices]);
    const shell = useMemo<ShellHandle>(
        () => ({
            open: (windowKey, arg) => {
                setMenuOpen(false);
                setWindows((list) => [...list.filter((window) => window.key !== windowKey), { key: windowKey, arg }]);
            },
            close: (windowKey) => setWindows((list) => list.filter((window) => window.key !== windowKey)),
            act: (windowKey, name, arg) => {
                // a game master only looks (#168): the server refuses the action anyway
                if (readOnly) return;
                router.post(
                    '/handeln',
                    { window: windowKey, name, argument: arg },
                    {
                        preserveState: true,
                        preserveScroll: true,
                        // the own action changed the round: the windows read it again
                        onSuccess: () => setVersion((count) => count + 1),
                    },
                );
            },
            version,
            notices,
        }),
        [version, notices, readOnly],
    );
    return (
        <ShellContext.Provider value={shell}>
            <div
                onClick={(event) => {
                    if (event.target instanceof Element) runAction(event.target, shell);
                }}
            >
                <header className="flex flex-wrap items-center gap-4">
                    <button
                        type="button"
                        className="btn-small"
                        aria-expanded={menuOpen}
                        onClick={() => setMenuOpen(!menuOpen)}
                    >
                        Menü
                    </button>
                    {menu?.header.astro !== false && (
                        <button type="button" className="btn-small" data-n="open" data-a="astro">
                            Horizont
                        </button>
                    )}
                    {header}
                </header>
                {menuOpen && <Menu state={menu} />}
                {step && !windows.some((window) => window.key === COMMAND) && <NextStrip step={step} />}
                {(menu?.header.band !== false || notices.some((notice) => notice.decision)) && (
                    <Band notices={notices} />
                )}
                <div data-map-slot>{map}</div>
                {children}
                <div data-windows>
                    {windows.map((window) => (
                        <WindowFrame key={window.key} window={window} />
                    ))}
                </div>
            </div>
        </ShellContext.Provider>
    );
}
