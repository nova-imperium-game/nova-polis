import { router } from '@inertiajs/react';
import AdminLayout from '../../components/AdminLayout';

interface Contact {
    from: string;
    to: string;
    kind: string;
    when: string;
}

interface Case {
    id: number;
    kind: string;
    accounts: [string, string];
    first: string;
    last: string;
    times: number;
    contacts: Contact[];
}

interface Props {
    detection: boolean;
    cases: Case[];
}

const HEADINGS = ['Konten', 'Erster Kontakt', 'Letzter Kontakt', 'Meldungen', 'Kontakte'];

const BUTTON = 'min-h-11 rounded bg-[#c9a227] px-3 text-[#0b0d12]';

/**
 * The detection of multiple accounts (Kat/L-10): the switch for the whole
 * server and the open cases. A case suspends nobody; „Erledigt“ closes it.
 */
export default function Mehrfachkonten({ detection, cases }: Props) {
    return (
        <AdminLayout title="Mehrfachkonten">
            <label className="flex min-h-11 items-center gap-3">
                <input
                    type="checkbox"
                    checked={detection}
                    onChange={(event) =>
                        router.put('/admin/mehrfachkonten/erkennung', {
                            active: event.target.checked ? '1' : '0',
                        })
                    }
                />
                Erkennung von Mehrfachkonten
            </label>
            <p className="mt-2 max-w-prose text-sm text-[#e8e4d8]/60">
                Zwei Konten, die eine Adresse teilen und miteinander gehandelt, gekämpft oder sich befreundet haben,
                werden hier gemeldet. Niemand wird gesperrt; du entscheidest.
            </p>
            <table className="mt-6 w-full text-left text-sm tabular-nums" aria-label="Offene Fälle">
                <thead className="text-xs text-[#e8e4d8]/60">
                    <tr>
                        {HEADINGS.map((heading) => (
                            <th key={heading} scope="col">
                                {heading}
                            </th>
                        ))}
                        <th scope="col">
                            <span className="sr-only">Aktion</span>
                        </th>
                    </tr>
                </thead>
                <tbody>
                    {cases.length === 0 && (
                        <tr>
                            <td colSpan={HEADINGS.length + 1} className="py-2 text-[#e8e4d8]/60">
                                Keine offenen Fälle.
                            </td>
                        </tr>
                    )}
                    {cases.map((item) => (
                        <tr key={item.id} className="border-t border-[#c9a227]/20 align-top">
                            <td className="py-1 pr-4">{item.accounts.join(' und ')}</td>
                            <td className="pr-4 whitespace-nowrap">{item.first}</td>
                            <td className="pr-4 whitespace-nowrap">{item.last}</td>
                            <td className="pr-4">{item.times}</td>
                            <td className="pr-4">
                                <ul>
                                    {item.contacts.map((contact) => (
                                        <li key={`${contact.when}-${contact.from}-${contact.to}-${contact.kind}`}>
                                            {contact.kind}: {contact.from} an {contact.to}, {contact.when}
                                        </li>
                                    ))}
                                </ul>
                            </td>
                            <td>
                                <button
                                    type="button"
                                    className={BUTTON}
                                    onClick={() => router.post(`/admin/mehrfachkonten/${item.id}/erledigt`)}
                                >
                                    Erledigt
                                </button>
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </AdminLayout>
    );
}
