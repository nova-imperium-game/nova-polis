import { Link } from '@inertiajs/react';
import AdminLayout from '../../components/AdminLayout';

interface Realm {
    seat: number;
    name: string;
    factor: string;
}

interface Mechanic {
    code: string;
    label: string;
    base: string;
    prices: string[];
}

interface Props {
    index: string;
    measured: string | null;
    realms: Realm[];
    mechanics: Mechanic[];
}

/** The tab „Preise“: what the standing mechanics cost now (#167). */
export default function Preise({ index, measured, realms, mechanics }: Props) {
    return (
        <AdminLayout title="Preise">
            <p>
                Preis = Grundpreis × Inflationsindex × Reichsfaktor, nie unter dem Grundpreis. Die Stellschrauben stehen
                unter <Link href="/admin/zahlen">Zahlen</Link>, System „pricing“, und gelten sofort.
            </p>
            <p className="mt-2">
                Inflationsindex <span data-testid="inflationsindex">{index}</span>
                {measured ? ` · zuletzt gemessen Spielzeit ${measured}` : ' · noch nicht gemessen'}
            </p>
            <table className="mt-4 w-full text-left">
                <thead>
                    <tr>
                        <th>Reich</th>
                        <th>Reichsfaktor</th>
                    </tr>
                </thead>
                <tbody>
                    {realms.map((realm) => (
                        <tr key={realm.seat}>
                            <td>{realm.name}</td>
                            <td>{realm.factor}</td>
                        </tr>
                    ))}
                </tbody>
            </table>
            <table className="mt-6 w-full text-left">
                <thead>
                    <tr>
                        <th>Dauermechanik</th>
                        <th>Grundpreis</th>
                        {realms.map((realm) => (
                            <th key={realm.seat}>{realm.name}</th>
                        ))}
                    </tr>
                </thead>
                <tbody>
                    {mechanics.map((mechanic) => (
                        <tr key={mechanic.code}>
                            <td>{mechanic.label}</td>
                            <td>{mechanic.base}</td>
                            {mechanic.prices.map((price, seat) => (
                                <td key={realms[seat]?.seat ?? seat}>{price}</td>
                            ))}
                        </tr>
                    ))}
                </tbody>
            </table>
        </AdminLayout>
    );
}
