// The Lexikon (`lex`) and its articles (`lex:<window>`): one article per
// window of the menu, made from the menu itself, so no text can disagree with
// the game (okf/features/v3-lexicanum-concept.md). An article of a window
// below the stage of the player is a stub: its title, what it is for and
// what opens it. Without „Alles zeigen“ such stubs are not listed, but a
// link to one still resolves.
import { usePage } from '@inertiajs/react';
import { MENU, type MenuEntry } from '../shell/menu';
import type { Shell } from '../shell/ShellContext';
import type { MenuState } from '../shell/stages';
import type { WindowDef } from './types';

const PREFIX = 'lex:';

function useMenu(): MenuState | null {
    return (usePage().props as { menu?: MenuState | null }).menu ?? null;
}

function entryOf(key: string): MenuEntry | undefined {
    return MENU.flatMap((group) => group.entries).find((entry) => entry.key === key);
}

/** The state of a window for the player; a window the server does not
 * name is open (the old test seeds have no menu). */
function stateOf(menu: MenuState | null, key: string) {
    return menu?.entries.find((entry) => entry.key === key) ?? null;
}

function Index({ shell }: { shell: Shell }) {
    const menu = useMenu();
    return (
        <div data-lexikon>
            {MENU.map((group) => {
                const listed = group.entries.filter((entry) => stateOf(menu, entry.key)?.state !== 'hidden');
                if (listed.length === 0) return null;
                return (
                    <section key={group.title} className="mb-3">
                        <h3 className="text-sm tracking-wide">{group.title.toUpperCase()}</h3>
                        <ul>
                            {listed.map((entry) => {
                                const state = stateOf(menu, entry.key);
                                return (
                                    <li key={entry.key}>
                                        <button
                                            type="button"
                                            className="btn-small flex w-full items-center justify-between gap-2 text-left"
                                            data-article={entry.key}
                                            data-state={state?.state ?? 'open'}
                                            onClick={() => shell.open(PREFIX + entry.key)}
                                        >
                                            <b>{entry.title}</b>
                                            <span className="text-sm opacity-80">
                                                {state?.state === 'locked' ? state.reason : entry.hint}
                                            </span>
                                        </button>
                                    </li>
                                );
                            })}
                        </ul>
                    </section>
                );
            })}
        </div>
    );
}

function Article({ target, shell }: { target: string; shell: Shell }) {
    const menu = useMenu();
    const entry = entryOf(target);
    if (!entry) return <p data-article-missing>Dazu gibt es keinen Artikel.</p>;
    const state = stateOf(menu, target);
    const open = !state || state.state === 'open';
    return (
        <article data-article-of={target} data-state={state?.state ?? 'open'}>
            <p>{entry.hint}</p>
            {open ? (
                <button type="button" className="btn-small mt-2" onClick={() => shell.open(target)}>
                    Fenster öffnen
                </button>
            ) : (
                <p className="mt-2" role="note">
                    {state?.reason}
                </p>
            )}
        </article>
    );
}

export const lexikonWindows: WindowDef[] = [
    {
        key: 'lex',
        local: true,
        title: () => 'Lexikon',
        render: (_view, shell) => <Index shell={shell} />,
    },
    {
        key: PREFIX,
        prefix: true,
        local: true,
        title: (window) => entryOf(window.slice(PREFIX.length))?.title ?? 'Lexikon',
        render: (_view, shell, key) => <Article target={key.slice(PREFIX.length)} shell={shell} />,
    },
];
