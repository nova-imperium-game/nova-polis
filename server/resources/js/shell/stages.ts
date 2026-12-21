// What the server sends about the stages (server/src/game/menu.rs): the menu
// state of the player and the next good step.

/** One entry of the menu as the stage of the player shows it. */
export interface MenuStateEntry {
    key: string;
    stage: number;
    state: 'open' | 'locked' | 'hidden';
    /** What opens it, such as „Öffnet mit Astronomie 1“; null when open. */
    reason: string | null;
}

/** The prop `menu` of the game page. */
export interface MenuState {
    stage: number;
    stage_name: string | null;
    show_all: boolean;
    entries: MenuStateEntry[];
    /** The parts of the page outside the menu: shown or not yet. */
    header: Record<string, boolean>;
}

/** The next good step of a new realm. */
export interface NextStep {
    what: string;
    reason: string;
    window: string;
}
