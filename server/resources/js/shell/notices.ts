// A notice of the band „Braucht dich“ as the server sends it
// (server/src/game/notices.rs).

export type Sheet = 'needs' | 'timeline' | 'radio' | 'reports' | 'universe';

export interface Notice {
    key: string;
    sheet: Sheet;
    decision: boolean;
    urgent: boolean;
    title: string;
    stake: string;
    window: string | null;
    category: string | null;
    left: string | null;
    since: string | null;
    mark: string | null;
    /** What a click on the row unfolds. */
    details: string[];
    /** The label of the button that opens `window`, else „Öffnen“. */
    button: string | null;
    /** Buttons with the unfolded details; each runs as if it sat in its window. */
    actions?: { label: string; name: string; argument: string; window: string }[];
}

export const SHEETS: { key: Sheet; title: string }[] = [
    { key: 'needs', title: 'Braucht dich' },
    { key: 'timeline', title: 'Zeitleiste' },
    { key: 'radio', title: 'Funk' },
    { key: 'reports', title: 'Berichte' },
    { key: 'universe', title: 'Universum' },
];

/** The marks the server knows (server/src/game/notices.rs). */
export const LATER = 'spaeter';
export const SEEN = 'gesehen';

/** What the band shows first: the most urgent decision not put off, else the
 * newest info not seen. */
export function bandHead(notices: Notice[]): Notice | undefined {
    return (
        notices.find((notice) => notice.decision && notice.mark !== LATER) ??
        notices.find((notice) => !notice.decision && notice.mark !== SEEN)
    );
}
