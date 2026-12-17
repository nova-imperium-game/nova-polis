import { Link, router } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';
import AdminLayout from '../../components/AdminLayout';
import LogTable, { type LogLine, ROLE_NAMES } from '../../components/admin/LogTable';

interface Filters {
    role: string;
    actor: string;
    action: string;
    text: string;
    from: string;
    until: string;
}

/** The query of the page for `filters`, empty fields left out. */
function query(filters: Filters, page?: number): Record<string, string> {
    const entries: [string, string][] = [
        ['rolle', filters.role],
        ['wer', filters.actor],
        ['aktion', filters.action],
        ['suche', filters.text],
        ['von', filters.from],
        ['bis', filters.until],
    ];
    const kept = Object.fromEntries(entries.filter(([, value]) => value.trim() !== ''));
    return page && page > 1 ? { ...kept, seite: String(page) } : kept;
}

function search(filters: Filters, page?: number): string {
    return new URLSearchParams(query(filters, page)).toString();
}

const FIELD = 'min-h-11 rounded border border-[#c9a227]/40 bg-transparent px-2';

/**
 * The Protokoll (#170): admin actions, interventions of the game masters
 * and player actions, filtered and paged on the server.
 */
export default function Protokoll({
    lines,
    filters,
    page,
    per_page: perPage,
    more,
}: {
    lines: LogLine[];
    filters: Filters;
    page: number;
    per_page: number;
    more: boolean;
}) {
    const [draft, setDraft] = useState<Filters>(filters);
    const change = (name: keyof Filters) => (value: string) => setDraft({ ...draft, [name]: value });
    const submit = (event: FormEvent) => {
        event.preventDefault();
        router.get('/admin/protokoll', query(draft));
    };
    const exported = search(filters);
    return (
        <AdminLayout title="Protokoll">
            <form onSubmit={submit} aria-label="Filter" className="flex flex-wrap items-end gap-3">
                <label className="grid gap-1 text-sm">
                    Rolle
                    <select
                        className={FIELD}
                        value={draft.role}
                        onChange={(event) => change('role')(event.target.value)}
                    >
                        <option value="">alle</option>
                        {Object.entries(ROLE_NAMES).map(([value, name]) => (
                            <option key={value} value={value}>
                                {name}
                            </option>
                        ))}
                    </select>
                </label>
                <label className="grid gap-1 text-sm">
                    Wer
                    <input
                        className={FIELD}
                        value={draft.actor}
                        onChange={(event) => change('actor')(event.target.value)}
                    />
                </label>
                <label className="grid gap-1 text-sm">
                    Aktion beginnt mit
                    <input
                        className={FIELD}
                        value={draft.action}
                        onChange={(event) => change('action')(event.target.value)}
                    />
                </label>
                <label className="grid gap-1 text-sm">
                    Suche
                    <input
                        className={FIELD}
                        value={draft.text}
                        onChange={(event) => change('text')(event.target.value)}
                    />
                </label>
                <label className="grid gap-1 text-sm">
                    Von
                    <input
                        type="date"
                        className={FIELD}
                        value={draft.from}
                        onChange={(event) => change('from')(event.target.value)}
                    />
                </label>
                <label className="grid gap-1 text-sm">
                    Bis
                    <input
                        type="date"
                        className={FIELD}
                        value={draft.until}
                        onChange={(event) => change('until')(event.target.value)}
                    />
                </label>
                <button type="submit" className="btn-small">
                    Anzeigen
                </button>
                <a
                    className="btn-small inline-flex items-center"
                    href={`/admin/protokoll/export${exported ? `?${exported}` : ''}`}
                >
                    Als CSV herunterladen
                </a>
            </form>
            <p className="mt-4 text-sm text-[#e8e4d8]/60" aria-live="polite">
                Seite {page}, je Seite {perPage} Zeilen
            </p>
            <div className="mt-2">
                <LogTable caption="Protokoll" lines={lines} />
            </div>
            <nav aria-label="Seiten" className="mt-4 flex gap-3">
                {page > 1 && (
                    <Link
                        className="btn-small inline-flex items-center"
                        href={`/admin/protokoll?${search(filters, page - 1)}`}
                    >
                        Neuere
                    </Link>
                )}
                {more && (
                    <Link
                        className="btn-small inline-flex items-center"
                        href={`/admin/protokoll?${search(filters, page + 1)}`}
                    >
                        Ältere
                    </Link>
                )}
            </nav>
        </AdminLayout>
    );
}
