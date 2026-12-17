// The key of the detail window of the map (server/src/game/map.rs, SELECTION).
export const SELECTION = 'auswahl';

/** One action of the card „Was kann ich hier tun?“, as the server sends it
 * (server/src/game/map.rs, `actions_of`). */
export interface CardAction {
    n: string;
    a: string;
    label: string;
    detail?: string;
    lock?: string;
    main: boolean;
}
