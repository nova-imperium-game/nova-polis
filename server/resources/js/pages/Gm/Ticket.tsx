// One ticket on the GM surface: its context, the conversation, the answer
// and the closing (Sys/Tickets, #729).
import { router, useForm } from '@inertiajs/react';
import GmLayout from '../../components/GmLayout';
import { menuTitle } from '../../shell/menu';
import { statusLabel } from '../../windows/Tickets';

interface Detail {
    id: number;
    text: string;
    category: string;
    seat: number;
    realm: string;
    status: string;
    when: string;
    context: {
        realm?: string;
        windows?: string[];
        round?: number;
        time?: string;
    };
    messages: { master: boolean; text: string; when: string }[];
}

export default function Ticket({ ticket, admin }: { ticket: Detail; admin: boolean }) {
    const form = useForm({ text: '' });
    const { context } = ticket;
    const windows = (context.windows ?? []).map((window) => menuTitle(window));
    return (
        <GmLayout title={`Ticket ${ticket.id}`} admin={admin}>
            <p>
                Kategorie: <b>{ticket.category}</b> · Stand: <b>{statusLabel(ticket.status)}</b>
            </p>
            <section aria-label="Kontext" className="mt-4 border border-[#c9a227]/40 p-3">
                <p>Reich: {ticket.realm}</p>
                <p>Offene Fenster: {windows.length > 0 ? windows.join(', ') : 'keine'}</p>
                <p>Runde {context.round}</p>
                <p>Spielzeit {context.time}</p>
            </section>
            <section aria-label="Verlauf" className="mt-4">
                <ul className="grid gap-2">
                    {ticket.messages.map((message, index) => (
                        <li key={index} className="border-t border-[#c9a227]/20 pt-1">
                            <b>{message.master ? 'Spielleitung' : ticket.realm}</b>{' '}
                            <small className="opacity-70">{message.when}</small>
                            <p>{message.text}</p>
                        </li>
                    ))}
                </ul>
            </section>
            {ticket.status !== 'closed' && (
                <form
                    aria-label="Antworten"
                    className="mt-4 grid max-w-xl gap-2"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.post(`/gm/tickets/${ticket.id}/antworten`, {
                            onSuccess: () => form.reset(),
                        });
                    }}
                >
                    <label className="grid gap-1">
                        Text
                        <textarea
                            className="rounded border border-[#c9a227]/40 bg-transparent px-2"
                            value={form.data.text}
                            onChange={(event) => form.setData('text', event.target.value)}
                        />
                    </label>
                    <button
                        type="submit"
                        className="rounded bg-[#c9a227] px-3 py-1 text-[#0b0d12] disabled:opacity-50"
                        disabled={form.processing || form.data.text.trim() === ''}
                    >
                        Senden
                    </button>
                </form>
            )}
            <div className="mt-4 flex gap-2">
                {ticket.status !== 'closed' && (
                    <button
                        type="button"
                        className="btn-small"
                        onClick={() => router.post(`/gm/tickets/${ticket.id}/schliessen`)}
                    >
                        Schließen
                    </button>
                )}
                <button
                    type="button"
                    className="btn-small"
                    onClick={() => router.post('/gm/ansehen', { seat: ticket.seat })}
                >
                    Spieleransicht
                </button>
            </div>
        </GmLayout>
    );
}
