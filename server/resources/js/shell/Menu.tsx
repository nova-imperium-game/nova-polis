// The menu (the study's `#menu-b` and `.menu`): the groups of windows and,
// once the universe is built, the list of the player's worlds.
import { MENU } from './menu';

export function Menu() {
    return (
        <nav
            aria-label="Menü"
            data-menu-panel
            className="menu grid gap-4 border border-[#c9a227]/40 p-3 sm:grid-cols-3"
        >
            {MENU.map((group) => (
                <div key={group.title}>
                    <h4 className="text-xs tracking-wide">{group.title.toUpperCase()}</h4>
                    <ul>
                        {group.entries.map((entry) => (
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
                        ))}
                    </ul>
                </div>
            ))}
        </nav>
    );
}
