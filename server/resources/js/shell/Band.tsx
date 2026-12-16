// The band „Braucht dich“ (the study's `#lage`): the most urgent thing in one
// line, a counter of what else waits, and the sheet with its tabs.
import { router } from '@inertiajs/react';
import { useState } from 'react';
import { bandHead, LATER, SEEN, SHEETS, type Notice, type Sheet } from './notices';

function markNotice(notice: Notice) {
    router.post(
        '/lage/markieren',
        { notice: notice.key, mark: notice.decision ? LATER : SEEN },
        { preserveState: true, preserveScroll: true },
    );
}

// A row opens in place when it has lines of its own, else a click on its title
// opens its window (the study's rows of `#lage .lbody`).
function NoticeRow({ notice }: { notice: Notice }) {
    const [unfolded, setUnfolded] = useState(false);
    const details = notice.details ?? [];
    return (
        <li
            className="flex flex-wrap items-baseline gap-x-3 border-b border-[#c9a227]/20 py-1"
            data-notice={notice.key}
        >
            {details.length > 0 ? (
                <button
                    type="button"
                    className="text-left font-bold"
                    aria-expanded={unfolded}
                    onClick={() => setUnfolded(!unfolded)}
                >
                    {notice.title}
                </button>
            ) : notice.window ? (
                <button type="button" className="text-left font-bold" data-n="lgo" data-a={notice.window}>
                    {notice.title}
                </button>
            ) : (
                <b>{notice.title}</b>
            )}
            {notice.left && <span>{notice.left}</span>}
            {notice.since && <span>{notice.since}</span>}
            {notice.stake && <span className="text-sm opacity-80">{notice.stake}</span>}
            {notice.window && (
                <button type="button" className="btn-small" data-n="lgo" data-a={notice.window}>
                    {notice.button ?? 'Öffnen'}
                </button>
            )}
            {unfolded && (
                <ul className="w-full text-sm" data-notice-details>
                    {details.map((detail) => (
                        <li key={detail}>{detail}</li>
                    ))}
                </ul>
            )}
            {unfolded && (notice.actions ?? []).length > 0 && (
                <div className="flex w-full gap-2">
                    {(notice.actions ?? []).map((action) => (
                        <button
                            key={`${action.name}${action.argument}`}
                            type="button"
                            className="btn-small"
                            data-n={action.name}
                            data-a={action.argument}
                            data-w={action.window}
                        >
                            {action.label}
                        </button>
                    ))}
                </div>
            )}
        </li>
    );
}

/** The tabs and rows of the sheet; also the detached window `lage`. */
export function SheetBody({ notices }: { notices: Notice[] }) {
    const [sheet, setSheet] = useState<Sheet>('needs');
    const [category, setCategory] = useState<string | null>(null);
    const shown = notices.filter(
        (notice) => notice.sheet === sheet && (category === null || notice.category === category),
    );
    const categories = [
        ...new Set(notices.filter((notice) => notice.sheet === sheet).flatMap((notice) => notice.category ?? [])),
    ];
    const open = notices.filter((notice) => notice.decision).length;
    return (
        <div data-lage-body>
            <div role="tablist" className="flex flex-wrap gap-1" data-lage-tabs>
                {SHEETS.map((entry) => (
                    <button
                        key={entry.key}
                        type="button"
                        role="entry"
                        aria-selected={sheet === entry.key}
                        className="btn-small uppercase"
                        onClick={() => {
                            setSheet(entry.key);
                            setCategory(null);
                        }}
                    >
                        {entry.title.toUpperCase()}
                    </button>
                ))}
            </div>
            {categories.length > 0 && (
                <div className="mt-1 flex gap-1">
                    {categories.map((name) => (
                        <button
                            key={name}
                            type="button"
                            aria-pressed={category === name}
                            className="btn-small"
                            onClick={() => setCategory(category === name ? null : name)}
                        >
                            {name}
                        </button>
                    ))}
                </div>
            )}
            {sheet === 'needs' && <p className="mt-1 text-sm">{open} offen</p>}
            <ul className="mt-1">
                {shown.map((notice) => (
                    <NoticeRow key={notice.key} notice={notice} />
                ))}
            </ul>
            {shown.length === 0 && <p className="mt-1 text-sm">Hier steht nichts.</p>}
        </div>
    );
}

export function Band({ notices }: { notices: Notice[] }) {
    const [open, setOpen] = useState(false);
    const head = bandHead(notices);
    const decisions = notices.filter((notice) => notice.decision);
    const infos = notices.filter((notice) => !notice.decision);
    const othersWaiting = decisions.length - (head?.decision ? 1 : 0);
    const counter = head?.decision
        ? `${othersWaiting > 0 ? `${othersWaiting} weitere · ` : ''}${infos.length} Infos`
        : `noch ${Math.max(infos.length - 1, 0)}`;
    const bandTag = head?.urgent ? 'DRINGEND' : head?.decision ? 'BRAUCHT DICH' : 'INFO';
    return (
        <section aria-label="Lage" data-lage className="border-y border-[#c9a227]/40 py-2">
            <div className="flex flex-wrap items-center gap-2">
                <button
                    type="button"
                    className="flex flex-1 flex-wrap items-baseline gap-2 text-left"
                    aria-expanded={open}
                    data-band-main
                    onClick={() => setOpen(!open)}
                >
                    {open ? (
                        <b>Lage</b>
                    ) : head ? (
                        <>
                            <span className="text-xs">{bandTag}</span>
                            <b data-n={head.window ? 'lgo' : undefined} data-a={head.window ?? undefined}>
                                {head.title}
                            </b>
                            {head.stake && <span className="text-sm">{head.stake}</span>}
                            {head.left && <span>{head.left}</span>}
                        </>
                    ) : (
                        <>
                            <b>Alles ruhig</b>
                            <span className="text-sm">Nichts wartet auf dich.</span>
                        </>
                    )}
                </button>
                {head?.window && (
                    <button type="button" className="btn-small" data-n="lgo" data-a={head.window}>
                        Öffnen
                    </button>
                )}
                {head && (
                    <button type="button" className="btn-small" onClick={() => markNotice(head)}>
                        {head.decision ? 'Später' : 'Zur Kenntnis'}
                    </button>
                )}
                {notices.length > 1 && (
                    <button type="button" className="btn-small" data-band-counter onClick={() => setOpen(true)}>
                        {counter}
                    </button>
                )}
                <button type="button" className="btn-small" data-n="ldet" aria-label="Als Fenster ablösen">
                    Ablösen
                </button>
            </div>
            {open && <SheetBody notices={notices} />}
        </section>
    );
}
