// One realm on the GM surface (#168): its worlds and stores, its actions
// with „Ausgleichen“, the interventions so far and the forms to book on a
// store, on the ore of the home world and to send a message. Every booking
// needs a reason; the GM decides whether the realm is told.
import { router, useForm } from '@inertiajs/react';
import GmLayout from '../../components/GmLayout';

interface Stock {
    good: string;
    label: string;
    amount: number;
}

interface World {
    place: string;
    name: string;
    stock: Stock[];
}

/** A booking „Ausgleichen“ proposes (server/src/game/master.rs). */
interface Booking {
    order: 'ore' | 'adjust';
    amount: number;
    world?: string;
    good?: string;
}

interface Action {
    seq: number;
    action: string;
    text: string;
    compensation: Booking[];
}

interface Intervention {
    seq: number;
    change: string;
    reason: string;
    told: string;
}

interface Realm {
    seat: number;
    name: string;
    ore: number;
    worlds: World[];
    goods: { good: string; label: string }[];
    actions: Action[];
    interventions: Intervention[];
}

const field = 'rounded border border-[#c9a227]/40 bg-transparent px-2 py-1';
const ACCEPT = 'rounded bg-[#c9a227] px-3 py-1 text-[#0b0d12]';

export default function Reich({ realm, admin }: { realm: Realm; admin: boolean }) {
    const first = realm.worlds[0]?.place ?? '';
    const store = useForm({
        order: 'adjust',
        seat: realm.seat,
        world: first,
        good: 'adamant',
        amount: '',
        reason: '',
        notify: true,
    });
    const oreForm = useForm({ order: 'ore', seat: realm.seat, amount: '', reason: '', notify: true });
    const message = useForm({ order: 'message', seat: realm.seat, reason: '', notify: true });
    const compensate = (booking: Booking, text: string) => {
        if (booking.order === 'ore') {
            oreForm.setData({ ...oreForm.data, amount: String(booking.amount), reason: `Ausgleich: ${text}` });
        } else {
            store.setData({
                ...store.data,
                world: booking.world ?? first,
                good: booking.good ?? 'adamant',
                amount: String(booking.amount),
                reason: `Ausgleich: ${text}`,
            });
        }
    };
    // the amount is typed as text and booked as a whole number
    store.transform((data) => ({ ...data, amount: Number(data.amount) }));
    oreForm.transform((data) => ({ ...data, amount: Number(data.amount) }));
    const send =
        (post: (url: string, options: { preserveScroll: boolean; onSuccess: () => void }) => void, after: () => void) =>
        (event: React.FormEvent) => {
            event.preventDefault();
            post('/gm/eingriff', { preserveScroll: true, onSuccess: after });
        };
    return (
        <GmLayout title={realm.name} admin={admin}>
            <p>
                Sitz {realm.seat} · Erz der Heimatwelt {realm.ore}{' '}
                <button
                    type="button"
                    className="btn-small"
                    onClick={() => router.post('/gm/ansehen', { seat: realm.seat })}
                >
                    Spieleransicht
                </button>
            </p>

            <section className="mt-6" aria-label="Welten">
                <h2 className="text-xl">Welten und Lager</h2>
                <table className="mt-2 text-left">
                    <thead>
                        <tr>
                            <th className="pr-4">Welt</th>
                            {realm.goods.map((good) => (
                                <th key={good.good} className="pr-3">
                                    {good.label}
                                </th>
                            ))}
                        </tr>
                    </thead>
                    <tbody>
                        {realm.worlds.map((world) => (
                            <tr key={world.place} className="border-t border-[#c9a227]/20">
                                <td className="pr-4">
                                    {world.name} ({world.place})
                                </td>
                                {world.stock.map((stock) => (
                                    <td key={stock.good} className="pr-3">
                                        {stock.amount}
                                    </td>
                                ))}
                            </tr>
                        ))}
                    </tbody>
                </table>
            </section>

            <div className="mt-6 grid gap-6 md:grid-cols-3">
                <form
                    aria-label="Lager buchen"
                    className="flex flex-col gap-2"
                    onSubmit={send(store.post, () => store.reset('amount', 'reason'))}
                >
                    <h2 className="text-xl">Lager buchen</h2>
                    <label className="flex flex-col">
                        Welt
                        <select
                            className={field}
                            value={store.data.world}
                            onChange={(event) => store.setData('world', event.target.value)}
                        >
                            {realm.worlds.map((world) => (
                                <option key={world.place} value={world.place}>
                                    {world.name} ({world.place})
                                </option>
                            ))}
                        </select>
                    </label>
                    <label className="flex flex-col">
                        Gut
                        <select
                            className={field}
                            value={store.data.good}
                            onChange={(event) => store.setData('good', event.target.value)}
                        >
                            {realm.goods.map((good) => (
                                <option key={good.good} value={good.good}>
                                    {good.label}
                                </option>
                            ))}
                        </select>
                    </label>
                    <Booking form={store} />
                </form>

                <form
                    aria-label="Erz buchen"
                    className="flex flex-col gap-2"
                    onSubmit={send(oreForm.post, () => oreForm.reset('amount', 'reason'))}
                >
                    <h2 className="text-xl">Erz buchen</h2>
                    <Booking form={oreForm} />
                </form>

                <form
                    aria-label="Nachricht"
                    className="flex flex-col gap-2"
                    onSubmit={send(message.post, () => message.reset('reason'))}
                >
                    <h2 className="text-xl">Nachricht</h2>
                    <label className="flex flex-col">
                        Text
                        <textarea
                            className={field}
                            value={message.data.reason}
                            onChange={(event) => message.setData('reason', event.target.value)}
                        />
                    </label>
                    <button type="submit" className={ACCEPT} disabled={message.processing}>
                        Senden
                    </button>
                </form>
            </div>

            <section className="mt-6" aria-label="Aktionen des Spielers">
                <h2 className="text-xl">Aktionen des Spielers</h2>
                <table className="mt-2 w-full text-left">
                    <tbody>
                        {realm.actions.map((action) => (
                            <tr key={action.seq} className="border-t border-[#c9a227]/20">
                                <td className="pr-4">{action.action}</td>
                                <td className="pr-4">{action.text}</td>
                                <td>
                                    {action.compensation.map((booking, index) => (
                                        <button
                                            key={index}
                                            type="button"
                                            className="btn-small mr-2"
                                            onClick={() => compensate(booking, action.text)}
                                        >
                                            Ausgleichen
                                        </button>
                                    ))}
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </section>

            <section className="mt-6" aria-label="Eingriffe">
                <h2 className="text-xl">Eingriffe der Spielleitung</h2>
                <table className="mt-2 w-full text-left">
                    <tbody>
                        {realm.interventions.map((done) => (
                            <tr key={done.seq} className="border-t border-[#c9a227]/20">
                                <td className="pr-4">{done.change}</td>
                                <td className="pr-4">{done.reason}</td>
                                <td>{done.told}</td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </section>
        </GmLayout>
    );
}

interface BookingForm {
    data: { amount: string; reason: string; notify: boolean };
    setData: (key: 'amount' | 'reason' | 'notify', value: string | boolean) => void;
    processing: boolean;
}

/** Amount, reason, „tell the player“ and the button of a booking. */
function Booking({ form }: { form: BookingForm }) {
    return (
        <>
            <label className="flex flex-col">
                Menge (minus zieht ab)
                <input
                    type="number"
                    className={field}
                    value={form.data.amount}
                    onChange={(event) => form.setData('amount', event.target.value)}
                />
            </label>
            <label className="flex flex-col">
                Grund
                <input
                    className={field}
                    value={form.data.reason}
                    onChange={(event) => form.setData('reason', event.target.value)}
                />
            </label>
            <label className="flex items-center gap-2">
                <input
                    type="checkbox"
                    checked={form.data.notify}
                    onChange={(event) => form.setData('notify', event.target.checked)}
                />
                Spieler benachrichtigen
            </label>
            <button type="submit" className={ACCEPT} disabled={form.processing}>
                Buchen
            </button>
        </>
    );
}
