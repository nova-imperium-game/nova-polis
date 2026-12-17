import { useMemo, useState } from 'react';
import AdminLayout from '../../components/AdminLayout';
import { ROLE_NAMES } from '../../components/admin/LogTable';

interface Account {
    id: number;
    name: string;
    role: string;
    seat: number | null;
    realm: string | null;
    status: string;
    since: string;
    last_action: string | null;
    actions: number;
}

type Column = 'name' | 'role' | 'realm' | 'status' | 'last_action' | 'actions';

const COLUMNS: { key: Column; label: string }[] = [
    { key: 'name', label: 'Konto' },
    { key: 'role', label: 'Rolle' },
    { key: 'realm', label: 'Reich' },
    { key: 'status', label: 'Stand' },
    { key: 'last_action', label: 'Letzte Aktion' },
    { key: 'actions', label: 'Aktionen im Zeitfenster' },
];

function compare(left: Account, right: Account, column: Column): number {
    const first = left[column] ?? '';
    const second = right[column] ?? '';
    return typeof first === 'number' && typeof second === 'number'
        ? first - second
        : String(first).localeCompare(String(second), 'de');
}

/**
 * Every account of the round (#170): sortable and filtered in the browser
 * (design system: data table).
 */
export default function Konten({ accounts, window_label: windowLabel }: { accounts: Account[]; window_label: string }) {
    const [wanted, setWanted] = useState('');
    const [sort, setSort] = useState<{ column: Column; down: boolean }>({
        column: 'name',
        down: false,
    });
    const shown = useMemo(() => {
        const needle = wanted.trim().toLowerCase();
        const kept = accounts.filter((account) =>
            [account.name, account.realm ?? '', account.status, ROLE_NAMES[account.role] ?? account.role]
                .join(' ')
                .toLowerCase()
                .includes(needle),
        );
        const sorted = [...kept].sort((left, right) => compare(left, right, sort.column));
        return sort.down ? sorted.reverse() : sorted;
    }, [accounts, wanted, sort]);
    return (
        <AdminLayout title="Konten">
            <div className="flex flex-wrap items-end gap-3">
                <label className="grid gap-1 text-sm">
                    Konten filtern
                    <input
                        className="min-h-11 rounded border border-[#c9a227]/40 bg-transparent px-2"
                        value={wanted}
                        onChange={(event) => setWanted(event.target.value)}
                    />
                </label>
                <p className="text-sm text-[#e8e4d8]/60" aria-live="polite">
                    {shown.length} von {accounts.length}; Zeitfenster {windowLabel}
                </p>
            </div>
            <table className="mt-4 w-full text-left text-sm tabular-nums">
                <caption className="sr-only">Konten der Runde</caption>
                <thead className="text-xs text-[#e8e4d8]/60">
                    <tr>
                        {COLUMNS.map((column) => {
                            const sorted = sort.column === column.key;
                            return (
                                <th
                                    key={column.key}
                                    scope="col"
                                    className="pr-4"
                                    aria-sort={sorted ? (sort.down ? 'descending' : 'ascending') : undefined}
                                >
                                    <button
                                        type="button"
                                        className={`min-h-11 ${sorted ? 'text-[#c9a227]' : ''}`}
                                        onClick={() =>
                                            setSort({
                                                column: column.key,
                                                down: sorted ? !sort.down : false,
                                            })
                                        }
                                    >
                                        {column.label}
                                        {sorted ? (sort.down ? ' ↓' : ' ↑') : ''}
                                    </button>
                                </th>
                            );
                        })}
                        <th scope="col">
                            <span className="sr-only">Öffnen</span>
                        </th>
                    </tr>
                </thead>
                <tbody>
                    {shown.length === 0 && (
                        <tr>
                            <td colSpan={COLUMNS.length + 1} className="py-2 text-[#e8e4d8]/60">
                                Keine Zeile passt zum Filter.
                            </td>
                        </tr>
                    )}
                    {shown.map((account) => (
                        <tr key={account.id} className="border-t border-[#c9a227]/20 hover:bg-[#c9a227]/5">
                            <td className="py-1 pr-4">{account.name}</td>
                            <td className="pr-4">{ROLE_NAMES[account.role] ?? account.role}</td>
                            <td className="pr-4">{account.realm ? `${account.realm} (Sitz ${account.seat})` : '–'}</td>
                            <td className="pr-4">{account.status}</td>
                            <td className="pr-4 whitespace-nowrap">{account.last_action ?? '–'}</td>
                            <td className="pr-4 text-right">{account.actions}</td>
                            <td className="whitespace-nowrap">
                                {account.seat !== null && (
                                    <span className="flex gap-3">
                                        <a className="underline" href={`/admin/spieler/${account.seat}`}>
                                            Akte
                                        </a>
                                        <a className="underline" href={`/gm/reiche/${account.seat}`}>
                                            In der Spielleitung öffnen
                                        </a>
                                    </span>
                                )}
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </AdminLayout>
    );
}
