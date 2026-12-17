// The window „Hilfe und Tickets“ (`ticket`, Sys/Tickets): the player files a
// ticket to the game master, with the windows open at that moment as its
// context, reads the answers and writes back. It reads and writes the
// tickets of the store itself (`/tickets`), not the world.
import { useCallback, useEffect, useState, type FormEvent } from 'react';
import { useShell } from '../shell/ShellContext';
import type { WindowDef } from './types';

/** The key of this window; it is never part of the context it records. */
const OWN_KEY = 'ticket';

/** What a ticket is called in the status column. */
const STATUS: Record<string, string> = {
    open: 'offen',
    answered: 'beantwortet',
    closed: 'geschlossen',
};

/** The status of a ticket in words. */
export function statusLabel(status: string): string {
    return STATUS[status] ?? status;
}

interface Category {
    id: number;
    name: string;
}

interface Entry {
    id: number;
    text: string;
    status: string;
    when: string;
}

interface Message {
    master: boolean;
    text: string;
    when: string;
}

interface Detail extends Entry {
    messages: Message[];
}

interface Overview {
    categories: Category[];
    tickets: Entry[];
}

/** Sends JSON to the server; whether it was accepted. */
async function send(url: string, body: Record<string, unknown>): Promise<boolean> {
    const response = await fetch(url, {
        method: 'POST',
        headers: { Accept: 'application/json', 'Content-Type': 'application/json' },
        body: JSON.stringify(body),
    });
    return response.ok;
}

/** Reads JSON from the server; null when it refuses. */
async function read<Shape>(url: string): Promise<Shape | null> {
    const response = await fetch(url, {
        headers: { Accept: 'application/json' },
    });
    return response.ok ? ((await response.json()) as Shape) : null;
}

const FIELD = 'w-full rounded border border-[#c9a227]/40 bg-transparent px-2 py-1';
const SUBMIT = 'rounded bg-[#c9a227] px-3 py-1 text-[#0b0d12] disabled:opacity-50';

function Conversation({ ticket, onChange }: { ticket: Detail; onChange: () => void }) {
    const [text, setText] = useState('');
    const [refused, setRefused] = useState(false);
    const submit = async (event: FormEvent) => {
        event.preventDefault();
        const done = await send(`/tickets/${ticket.id}/antworten`, { text });
        setRefused(!done);
        if (done) {
            setText('');
            onChange();
        }
    };
    return (
        <div className="mt-3">
            <h3 className="text-sm tracking-wide">
                {ticket.text.toUpperCase()} ({statusLabel(ticket.status)})
            </h3>
            <ul className="mt-2 grid gap-1">
                {ticket.messages.map((message, index) => (
                    <li key={index} className="border-t border-[#c9a227]/20 pt-1">
                        <b>{message.master ? 'Spielleitung' : 'Du'}</b>{' '}
                        <small className="opacity-70">{message.when}</small>
                        <p>{message.text}</p>
                    </li>
                ))}
            </ul>
            {ticket.status === 'closed' ? (
                <p className="mt-3">Geschlossen. Für etwas Neues melde ein neues Ticket.</p>
            ) : (
                <form aria-label="Antworten" className="mt-3 grid gap-2" onSubmit={submit}>
                    <label className="grid gap-1">
                        Text
                        <textarea className={FIELD} value={text} onChange={(event) => setText(event.target.value)} />
                    </label>
                    {refused && <p role="alert">Das ging nicht: der Text ist leer oder zu lang.</p>}
                    <button type="submit" className={SUBMIT} disabled={text.trim() === ''}>
                        Senden
                    </button>
                </form>
            )}
        </div>
    );
}

function TicketWindow() {
    const shell = useShell();
    const [overview, setOverview] = useState<Overview>({
        categories: [],
        tickets: [],
    });
    const [category, setCategory] = useState('');
    const [text, setText] = useState('');
    const [sent, setSent] = useState(false);
    const [refused, setRefused] = useState(false);
    const [opened, setOpened] = useState<number | null>(null);
    const [detail, setDetail] = useState<Detail | null>(null);
    const reload = useCallback(async () => {
        const fresh = await read<Overview>('/tickets');
        if (fresh) setOverview(fresh);
        if (opened !== null) setDetail(await read<Detail>(`/tickets/${opened}`));
    }, [opened]);
    useEffect(() => {
        void reload();
    }, [reload, shell.version]);
    const first = overview.categories[0]?.id;
    const chosen = overview.categories.some((entry) => String(entry.id) === category)
        ? category
        : first === undefined
          ? ''
          : String(first);
    const submit = async (event: FormEvent) => {
        event.preventDefault();
        const windows = shell.windows.filter((window) => window !== OWN_KEY);
        const done = await send('/tickets', {
            category: Number(chosen),
            text,
            windows,
        });
        setRefused(!done);
        if (done) {
            setText('');
            // the confirmation comes once the list is read again: nothing is in flight then
            await reload();
        }
        setSent(done);
    };
    return (
        <div>
            <form aria-label="Ticket melden" className="grid gap-2" onSubmit={submit}>
                <label className="grid gap-1">
                    Kategorie
                    <select className={FIELD} value={chosen} onChange={(event) => setCategory(event.target.value)}>
                        {overview.categories.map((entry) => (
                            <option key={entry.id} value={entry.id}>
                                {entry.name}
                            </option>
                        ))}
                    </select>
                </label>
                <label className="grid gap-1">
                    Was ist passiert?
                    <textarea
                        className={FIELD}
                        value={text}
                        onChange={(event) => {
                            setText(event.target.value);
                            setSent(false);
                        }}
                    />
                </label>
                {refused && <p role="alert">Das ging nicht: der Text ist leer oder zu lang.</p>}
                {sent && <p role="status">Dein Ticket ist bei der Spielleitung.</p>}
                <button type="submit" className={SUBMIT} disabled={text.trim() === '' || chosen === ''}>
                    Senden
                </button>
            </form>
            <h3 className="mt-4 text-sm tracking-wide">DEINE TICKETS</h3>
            {overview.tickets.length === 0 && <p>Noch keine Tickets.</p>}
            <ul className="grid gap-1">
                {overview.tickets.map((entry) => (
                    <li key={entry.id}>
                        <button
                            type="button"
                            className="text-left"
                            aria-pressed={opened === entry.id}
                            onClick={() => setOpened(entry.id)}
                        >
                            {entry.text} <small className="opacity-70">({statusLabel(entry.status)})</small>
                        </button>
                    </li>
                ))}
            </ul>
            {opened !== null && detail?.id === opened && (
                <Conversation ticket={detail} onChange={() => void reload()} />
            )}
        </div>
    );
}

export const ticketWindows: WindowDef[] = [
    {
        key: OWN_KEY,
        local: true,
        title: () => 'Hilfe und Tickets',
        render: () => <TicketWindow />,
    },
];
