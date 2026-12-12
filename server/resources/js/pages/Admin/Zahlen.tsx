import { useForm, usePage } from '@inertiajs/react';
import AdminLayout from '../../components/AdminLayout';

interface Row {
    code: string;
    label: string;
    system: string;
    unit: string;
    lowest: number;
    highest: number;
    value: number;
    editable: boolean;
    from: string | null;
}

interface Refused {
    code: string;
    message: string;
}

function isRefused(value: unknown): value is Refused {
    return typeof value === 'object' && value !== null && 'code' in value && 'message' in value;
}

function NumberRow({ entry, refused }: { entry: Row; refused: string | null }) {
    const form = useForm({ value: String(entry.value) });
    return (
        <tr className="border-t border-[#c9a227]/20">
            <td className="py-1 pr-4">{entry.label}</td>
            <td className="pr-4 font-mono text-sm">{entry.code}</td>
            <td className="pr-4" data-testid="wert">
                {entry.value}
            </td>
            <td className="pr-4 text-sm">
                {entry.lowest} bis {entry.highest} {entry.unit}
            </td>
            <td className="pr-2">
                <input
                    type="number"
                    aria-label={`Neuer Wert für ${entry.label}`}
                    className="w-32 rounded border border-[#c9a227]/40 bg-transparent px-2"
                    value={form.data.value}
                    disabled={!entry.editable}
                    onChange={(event) => form.setData('value', event.target.value)}
                />
            </td>
            <td className="pr-4">
                <button
                    type="button"
                    className="rounded bg-[#c9a227] px-2 text-[#0b0d12] disabled:opacity-50"
                    disabled={!entry.editable || form.processing}
                    onClick={() => form.put(`/admin/zahlen/${entry.code}`, { preserveScroll: true })}
                >
                    Speichern
                </button>
            </td>
            <td className="text-sm">
                {!entry.editable && 'nur zwischen zwei Runden'}
                {refused && <span className="text-[#e07a5f]">{refused}</span>}
                {!refused && entry.from && `gilt ab Spielzeit ${entry.from}`}
            </td>
        </tr>
    );
}

export default function Zahlen({ rows }: { rows: Row[] }) {
    const refused = usePage().flash.refused;
    const problem = isRefused(refused) ? refused : null;
    return (
        <AdminLayout title="Zahlen">
            <table className="w-full text-left">
                <thead>
                    <tr>
                        <th>Zahl</th>
                        <th>Code</th>
                        <th>Wert</th>
                        <th>Bereich</th>
                        <th>Neuer Wert</th>
                        <th aria-label="Speichern" />
                        <th>Stand</th>
                    </tr>
                </thead>
                <tbody>
                    {rows.map((entry) => (
                        <NumberRow
                            key={`${entry.code}:${entry.value}`}
                            entry={entry}
                            refused={problem?.code === entry.code ? problem.message : null}
                        />
                    ))}
                </tbody>
            </table>
        </AdminLayout>
    );
}
